pub const DESIGN_PRESET: &str = include_str!("../preset/design-preset.md");

pub fn build_prefix() -> String {
    format!(
        "[시스템 지침 — 빠릿디자인]\n\n{}\n\n\
         위 지침을 현재 세션 동안 유지한다. 이후 사용자 메시지에 답하기 시작하라.\n\n\
         ---\n\n",
        DESIGN_PRESET
    )
}
