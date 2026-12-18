use emberfield_sim::{i18n::tr, save::Language};
#[test]
fn russian_help_does_not_promise_automatic_evolution() {
    let s = tr(Language::Ru, "arsenal.detail");
    assert!(
        !s.contains("автоматически"),
        "all six evolutions require collecting a chest after satisfying the recipe"
    );
}
#[test]
fn english_help_does_not_promise_automatic_evolution() {
    let s = tr(Language::En, "arsenal.detail");
    assert!(
        !s.contains("automatically"),
        "all six evolutions require collecting a chest after satisfying the recipe"
    );
}
