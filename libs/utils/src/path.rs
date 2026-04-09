pub fn sanitize_filename(name: &str) -> String {
    // 替换常见的非法路径字符
    let mut sanitized: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ', // 用空格替换非法字符
            _ => c,
        })
        .collect();

    // 移除多余的连续空格
    sanitized = sanitized.split_whitespace().collect::<Vec<&str>>().join(" ");

    // 移除两端的空格和Windows不允许的尾随点（.）
    sanitized.trim_end_matches(['.', ' '].as_ref()).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(sanitize_filename("a/b\\c:d*e?f\"g<h>i|j"), "a b c d e f g h i j");
        assert_eq!(sanitize_filename("正常番剧名称."), "正常番剧名称");
        assert_eq!(sanitize_filename("   带空格的名称   "), "带空格的名称");
        assert_eq!(sanitize_filename("[组名] 番剧名 / 副标题"), "[组名] 番剧名 副标题");
    }
}
