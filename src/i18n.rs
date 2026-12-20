// 逻辑层错误/提示文案的本地化入口
//
// 管道（parse / eval / codec / store）与回复规则（model / matcher / expr）不再硬编码中文：
// 统一用 `tr(key, &[...])` 取 `locales/errors.yml` 的 `pipeline_error.*` / `reply_error.*` 词条。
// 每条词条都是整句模板（`%{name}` 具名参数），不拼接语序碎片。

use rust_i18n::t;

/// 按当前界面语言取词条并替换 `%{name}` 占位符
pub fn tr(key: &str, args: &[(&str, String)]) -> String {
    tr_in(rust_i18n::locale().as_ref(), key, args)
}

/// 指定 locale 的版本（测试与兜底用）
pub fn tr_in(locale: &str, key: &str, args: &[(&str, String)]) -> String {
    let mut out = t!(key, locale = locale).to_string();
    for (name, value) in args {
        out = out.replace(&format!("%{{{}}}", name), value);
    }
    out
}

/// 测试辅助：历史用例断言中文文案，固定 locale 为 zh-CN（避免受默认 en 影响）
#[cfg(test)]
pub fn pin_zh() {
    rust_i18n::set_locale("zh-CN");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_key_and_named_args() {
        let zh = tr_in(
            "zh-CN",
            "pipeline_error.step_failure",
            &[("step", "2".into())],
        );
        let en = tr_in("en", "pipeline_error.step_failure", &[("step", "2".into())]);
        assert!(zh.contains('2'));
        assert!(en.contains('2'));
        assert_ne!(zh, en);
        assert!(zh.contains("第"));
    }

    #[test]
    fn translates_across_locales() {
        for locale in ["ja", "de", "ru", "pt-BR", "es"] {
            let text = tr_in(
                locale,
                "pipeline_error.step_failure",
                &[("step", "3".into())],
            );
            assert!(text.contains('3'), "{}: {}", locale, text);
            assert!(!text.contains("第"), "{}: {}", locale, text);
        }
    }
}
