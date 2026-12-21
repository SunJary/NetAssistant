// 密钥存储（系统钥匙串优先，无钥匙串环境降级本地文件并告警）
//
// 规划 D18：配置文件里只保存密钥名称，密钥材料永远不进 netassistant_config.json。
// - Windows：凭据管理器（keyring 的 windows-native）
// - macOS：Keychain（apple-native）
// - 其他平台或钥匙串不可用：降级到配置目录下的 secrets.json，日志明确告警，
//   UI 通过 `backend()` 显示「密钥未受保护」。
//
// 密钥是**全局**的：不绑定连接，同一把密钥可以在任意连接的管道里按名称引用。
// 运行期不访问钥匙串：管道加载时由 store::compile 调用 `get` 取一次并快照到内存。

use crate::config::storage::ConfigStorage;
use log::warn;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// 密钥后端
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretBackend {
    /// 系统钥匙串
    Keyring,
    /// 本地明文文件（无钥匙串环境）
    PlainFile,
    /// 进程内（测试用）
    #[allow(dead_code)]
    Memory,
}

impl SecretBackend {
    pub fn is_protected(self) -> bool {
        matches!(self, SecretBackend::Keyring)
    }

    pub fn label(self) -> String {
        match self {
            SecretBackend::Keyring => crate::i18n::tr("pipeline_error.backend_keyring", &[]),
            SecretBackend::PlainFile => crate::i18n::tr("pipeline_error.backend_plain_file", &[]),
            SecretBackend::Memory => crate::i18n::tr("pipeline_error.backend_memory", &[]),
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn keyring_get(name: &str) -> Result<String, ()> {
    let entry = keyring::Entry::new("NetAssistant", name).map_err(|_| ())?;
    entry.get_password().map_err(|_| ())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn keyring_get(_name: &str) -> Result<String, ()> {
    Err(())
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn keyring_set(name: &str, value: &str) -> Result<(), String> {
    let entry =
        keyring::Entry::new("NetAssistant", name).map_err(|e| format!("钥匙串不可用: {}", e))?;
    entry
        .set_password(value)
        .map_err(|e| format!("写入钥匙串失败: {}", e))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn keyring_set(_name: &str, _value: &str) -> Result<(), String> {
    Err("当前平台不支持系统钥匙串".to_string())
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn keyring_delete(name: &str) -> Result<(), String> {
    let entry =
        keyring::Entry::new("NetAssistant", name).map_err(|e| format!("钥匙串不可用: {}", e))?;
    // 条目不存在也算删除成功
    let _ = entry.delete_credential();
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn keyring_delete(_name: &str) -> Result<(), String> {
    Ok(())
}

struct StoreState {
    backend: SecretBackend,
    cache: HashMap<String, String>,
    /// 问过钥匙串但确实没有的名称。
    ///
    /// 没有它，界面每帧给每个密钥打「已保存」标记、每次编译取快照都会去问一次操作系统，
    /// 而失败是不会进缓存的——缺密钥时反而最容易反复打钥匙串（macOS 上还可能弹窗）。
    absent: HashSet<String>,
}

/// 全局密钥存储（所有连接共享一份）
pub struct SecretStore {
    state: Mutex<StoreState>,
}

impl SecretStore {
    /// 打开全局密钥存储。任何失败都不阻塞启动，只降级并告警。
    pub fn new() -> Self {
        let (backend, cache) = if Self::keyring_available() {
            (SecretBackend::Keyring, HashMap::new())
        } else {
            warn!("=== 系统钥匙串不可用，密钥将保存在本地明文中 ===");
            (SecretBackend::PlainFile, Self::load_plain_file())
        };
        Self {
            state: Mutex::new(StoreState {
                backend,
                cache,
                absent: HashSet::new(),
            }),
        }
    }

    /// 仅用于单元测试：不触碰系统钥匙串与文件
    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self {
            state: Mutex::new(StoreState {
                backend: SecretBackend::Memory,
                cache: HashMap::new(),
                absent: HashSet::new(),
            }),
        }
    }

    fn keyring_available() -> bool {
        cfg!(any(target_os = "windows", target_os = "macos"))
    }

    fn plain_file_path() -> std::path::PathBuf {
        ConfigStorage::get_config_dir().join("secrets.json")
    }

    fn load_plain_file() -> HashMap<String, String> {
        let path = Self::plain_file_path();
        let Ok(text) = std::fs::read_to_string(&path) else {
            return HashMap::new();
        };
        // 扁平结构：{ 名称: 值 }；旧版本按连接嵌套，解析失败时按空表处理
        let Ok(all) = serde_json::from_str::<HashMap<String, String>>(&text) else {
            warn!("=== secrets.json 无法解析，按空密钥表处理 ===");
            return HashMap::new();
        };
        all
    }

    fn save_plain_file(&self, entries: &HashMap<String, String>) {
        let path = Self::plain_file_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match serde_json::to_string_pretty(entries) {
            Ok(text) => {
                if let Err(e) = std::fs::write(&path, text) {
                    warn!("=== 保存密钥文件失败: {} ===", e);
                }
            }
            Err(e) => warn!("=== 序列化密钥失败: {} ===", e),
        }
    }

    /// 当前后端（UI 用来提示「密钥未受保护」）
    pub fn backend(&self) -> SecretBackend {
        self.state
            .lock()
            .map(|state| state.backend)
            .unwrap_or(SecretBackend::PlainFile)
    }

    /// 读取密钥文本（命中缓存后不再访问后端）
    pub fn get(&self, name: &str) -> Option<String> {
        let mut state = self.state.lock().ok()?;
        if let Some(value) = state.cache.get(name) {
            return Some(value.clone());
        }
        // 上次已经问过钥匙串、确认没有这个条目，别再问一遍
        if state.absent.contains(name) {
            return None;
        }
        match state.backend {
            SecretBackend::Keyring => match keyring_get(name) {
                Ok(password) => {
                    state.cache.insert(name.to_string(), password.clone());
                    Some(password)
                }
                Err(()) => {
                    state.absent.insert(name.to_string());
                    None
                }
            },
            SecretBackend::PlainFile => None,
            SecretBackend::Memory => None,
        }
    }

    /// 某个名称是否已录入密钥（钥匙串无法枚举，用它给 UI 打「已保存」标记）
    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    /// 写入密钥
    pub fn set(&self, name: &str, value: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("密钥名称不能为空".to_string());
        }
        if value.is_empty() {
            return Err("密钥内容不能为空".to_string());
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| "密钥存储被占用".to_string())?;
        // 刚写过就不算「确认不存在」了
        state.absent.remove(name);
        match state.backend {
            SecretBackend::Keyring => {
                keyring_set(name, value)?;
                state.cache.insert(name.to_string(), value.to_string());
                Ok(())
            }
            SecretBackend::PlainFile => {
                state.cache.insert(name.to_string(), value.to_string());
                self.save_plain_file(&state.cache);
                Ok(())
            }
            SecretBackend::Memory => {
                state.cache.insert(name.to_string(), value.to_string());
                Ok(())
            }
        }
    }

    /// 删除密钥（编辑器「密钥」页签删除时调用）
    pub fn remove(&self, name: &str) -> Result<(), String> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "密钥存储被占用".to_string())?;
        state.cache.remove(name);
        state.absent.insert(name.to_string());
        match state.backend {
            SecretBackend::Keyring => keyring_delete(name),
            SecretBackend::PlainFile => {
                self.save_plain_file(&state.cache);
                Ok(())
            }
            SecretBackend::Memory => Ok(()),
        }
    }

    /// 列出已存在的密钥名称（钥匙串无法枚举，用配置里的 `key_names` 作为清单）
    /// 取密钥原文快照（不做格式解释；十六进制由管道里显式 `hex_decode` 处理）
    pub fn snapshot(&self, names: &[String]) -> HashMap<String, Arc<str>> {
        let mut out = HashMap::new();
        for name in names {
            if let Some(text) = self.get(name) {
                out.insert(name.clone(), Arc::from(text.trim()));
            }
        }
        out
    }
}

impl Default for SecretStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_store_roundtrip() {
        let store = SecretStore::in_memory();
        assert_eq!(store.backend(), SecretBackend::Memory);
        assert!(store.get("sm4_a").is_none());
        store
            .set("sm4_a", "00112233445566778899aabbccddeeff")
            .unwrap();
        assert!(store.has("sm4_a"));
        let keys = store.snapshot(&["sm4_a".to_string()]);
        // 快照保留原文，不做十六进制解码（解码由管道里的 hex_decode 负责）
        assert_eq!(keys["sm4_a"].as_ref(), "00112233445566778899aabbccddeeff");
        store.remove("sm4_a").unwrap();
        assert!(store.get("sm4_a").is_none());
        // 删除后进「确认不存在」缓存：下一次 has/get 不再打钥匙串
        assert!(store.state.lock().unwrap().absent.contains("sm4_a"));
    }

    #[test]
    fn test_set_rejects_empty() {
        let store = SecretStore::in_memory();
        assert!(store.set("", "x").is_err());
        assert!(store.set("k", "").is_err());
    }
}
