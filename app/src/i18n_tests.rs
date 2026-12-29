use super::{AppLanguage, set_language, tr, zh_cn};

#[test]
#[serial_test::serial(language)]
fn tr_passes_through_in_english() {
    set_language(AppLanguage::English);
    assert_eq!(tr("Appearance"), "Appearance");
    assert_eq!(tr("not in the dictionary"), "not in the dictionary");
}

#[test]
#[serial_test::serial(language)]
fn tr_translates_known_strings_in_chinese() {
    set_language(AppLanguage::SimplifiedChinese);
    assert_eq!(tr("Appearance"), "外观");
    assert_eq!(tr("Settings"), "设置");
    assert_eq!(tr("New Window"), "新建窗口");
    set_language(AppLanguage::English);
}

#[test]
#[serial_test::serial(language)]
fn tr_falls_back_to_english_for_unknown_strings() {
    set_language(AppLanguage::SimplifiedChinese);
    assert_eq!(
        tr("some brand new upstream string"),
        "some brand new upstream string"
    );
    set_language(AppLanguage::English);
}

#[test]
#[serial_test::serial(language)]
fn tr_switches_back_to_english() {
    set_language(AppLanguage::SimplifiedChinese);
    assert_eq!(tr("Appearance"), "外观");
    assert_eq!(tr("Slash command: /agent"), "斜杠命令：/agent");
    set_language(AppLanguage::English);
    assert_eq!(tr("Appearance"), "Appearance");
    assert_eq!(tr("Slash command: /agent"), "Slash command: /agent");
}

#[test]
fn dropdown_labels_use_native_names() {
    assert_eq!(AppLanguage::English.as_dropdown_label(), "English");
    assert_eq!(
        AppLanguage::SimplifiedChinese.as_dropdown_label(),
        "简体中文"
    );
    assert_eq!(AppLanguage::all().len(), 2);
}

#[test]
fn settings_descriptions_and_choices_have_chinese_translations() {
    assert_eq!(zh_cn::translate("Font weight"), Some("字重"));
    assert_eq!(zh_cn::translate("Always ask"), Some("总是询问"));
    assert_eq!(zh_cn::translate("API schema"), Some("API 协议"));
    assert_eq!(
        zh_cn::translate("Used for characters missing from the terminal font."),
        Some("用于显示终端字体中缺失的字符。")
    );
    assert_eq!(
        zh_cn::translate("This setting is not synced to your other devices"),
        Some("此设置不会同步到你的其他设备")
    );
}

#[test]
#[serial_test::serial(language)]
fn settings_navigation_translates_without_changing_persisted_slugs() {
    use crate::settings_view::SettingsSection;

    set_language(AppLanguage::SimplifiedChinese);
    assert_eq!(SettingsSection::Account.to_string(), "账户");
    assert_eq!(SettingsSection::Appearance.to_string(), "外观");
    assert_eq!(SettingsSection::Features.to_string(), "功能");
    assert_eq!(SettingsSection::Privacy.to_string(), "隐私");
    assert_eq!(SettingsSection::Account.slug(), "Account");
    assert_eq!(
        SettingsSection::WarpCloudAgentAPIKeys.slug(),
        "Oz Cloud API Keys"
    );
    assert_eq!(
        SettingsSection::from_slug("Appearance"),
        Some(SettingsSection::Appearance)
    );
    set_language(AppLanguage::English);
    assert_eq!(SettingsSection::Appearance.to_string(), "Appearance");
}

#[test]
#[serial_test::serial(language)]
fn changing_the_language_setting_updates_translation_without_restarting() {
    use settings::Setting as _;
    use warpui::{App, SingletonEntity as _};

    use crate::settings::LanguageSettings;
    use crate::test_util::settings::initialize_settings_for_tests;

    App::test((), |mut app| async move {
        initialize_settings_for_tests(&mut app);
        app.update(super::init);
        LanguageSettings::handle(&app).update(&mut app, |settings, ctx| {
            settings
                .app_language
                .set_value(AppLanguage::SimplifiedChinese, ctx)
                .unwrap();
        });
        assert_eq!(tr("Font weight"), "字重");
        LanguageSettings::handle(&app).update(&mut app, |settings, ctx| {
            settings
                .app_language
                .set_value(AppLanguage::English, ctx)
                .unwrap();
        });
        assert_eq!(tr("Font weight"), "Font weight");
    });
}
