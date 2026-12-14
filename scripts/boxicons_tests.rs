use super::*;

#[test]
fn classes_aliases_and_modifiers() {
    let css =
        r#".bx-one:before,.bxs-alias:before{content:"\e901"}.bxl-two:before{content:"\ea02"}"#;
    let html = r#"<i class = "bx bx-one bx-rotate-90"></i><b class='bxs-alias bx-flip-horizontal'>bx-unused</b>"#;
    let js = "node.classList.add('bxl-two');";
    assert_eq!(points(css, html, js).unwrap(), "e901,ea02");
}

#[test]
fn unknown_icons_stop_generation() {
    let err = points("", "<i class='bx-zzz'>", "'bx-aa bx-zzz'").unwrap_err();
    assert_eq!(err, "unresolved icon classes: bx-aa, bx-zzz");
}

#[test]
fn never_replace_a_font_with_an_empty_subset() {
    assert!(points("", "", "").is_err());
}
