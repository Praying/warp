use super::*;
use crate::i18n::{AppLanguage, set_language};
use crate::menu::MenuItemFields;

#[test]
#[serial_test::serial(language)]
fn translated_dropdown_option_is_searchable_with_its_original_label_preserved() {
    let item = MenuItem::<DropdownAction>::Item(MenuItemFields::new("Always"));

    set_language(AppLanguage::SimplifiedChinese);
    assert!(FilterableDropdown::<()>::item_matches_filter(&item, "总是"));
    assert!(FilterableDropdown::<()>::item_matches_filter(
        &item, "always"
    ));
    assert!(!FilterableDropdown::<()>::item_matches_filter(
        &item, "从不"
    ));
    assert_eq!(FilterableDropdown::<()>::item_label(&item), Some("Always"));
    set_language(AppLanguage::English);
    assert!(!FilterableDropdown::<()>::item_matches_filter(
        &item, "总是"
    ));
    assert!(FilterableDropdown::<()>::item_matches_filter(
        &item, "always"
    ));
}

#[test]
#[serial_test::serial(language)]
fn user_defined_names_matching_translation_keys_display_verbatim() {
    let model = DropdownItem::new_verbatim("Medium", ());
    let item = MenuItem::<DropdownAction>::from(&model);
    set_language(AppLanguage::SimplifiedChinese);
    assert_ne!(tr("Medium"), "Medium");
    assert_eq!(item.fields().unwrap().display_label(), "Medium");
    assert!(FilterableDropdown::<()>::item_matches_filter(
        &item, "medium"
    ));
    assert!(!FilterableDropdown::<()>::item_matches_filter(
        &item,
        &tr("Medium")
    ));
    set_language(AppLanguage::English);
}
