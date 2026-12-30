//! ListStudio interface language preference and lightweight UI translations.
use std::sync::{OnceLock, RwLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language { Russian, English }

impl Language {
    pub fn label(self) -> &'static str {
        match self { Self::Russian => "Русский", Self::English => "English" }
    }
}

fn current() -> &'static RwLock<Language> {
    static LANG: OnceLock<RwLock<Language>> = OnceLock::new();
    LANG.get_or_init(|| RwLock::new(load()))
}

fn path() -> std::path::PathBuf {
    rustudio_core::paths::config().join("liststudio-language.json")
}

fn load() -> Language {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(s) = std::fs::read_to_string(path()) {
        return if s.trim().eq_ignore_ascii_case("en") { Language::English } else { Language::Russian };
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("liststudio_language").ok().flatten()) {
        return if s == "en" { Language::English } else { Language::Russian };
    }
    Language::Russian
}

pub fn language() -> Language { *current().read().unwrap_or_else(|e| e.into_inner()) }

pub fn set_language(lang: Language) {
    *current().write().unwrap_or_else(|e| e.into_inner()) = lang;
    let value = match lang { Language::Russian => "ru", Language::English => "en" };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let p = path();
        if let Some(parent) = p.parent() { let _ = std::fs::create_dir_all(parent); }
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, value).is_ok() { let _ = std::fs::rename(tmp, p); }
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("liststudio_language", value);
    }
}

pub fn tr(s: &'static str) -> &'static str {
    if language() == Language::English { return s; }
    match s {
        "Home" => "Главная", "Model" => "Модель", "Avatar" => "Аватар",
        "Script" => "Скрипт", "Plugins" => "Плагины",
        "Test" => "Тест", "Test Here" => "Тест здесь", "Run" => "Запуск",
        "Server & Clients" => "Сервер и клиенты",
        "File" => "Файл", "Edit" => "Правка", "View" => "Вид", "Window" => "Окно",
        "Help" => "Справка",
        "New" => "Создать", "Open" => "Открыть", "Save" => "Сохранить", "Save As" => "Сохранить как",
        "Recent" => "Недавние", "Close" => "Закрыть", "Exit" => "Выход", "Undo" => "Отменить",
        "Redo" => "Повторить", "Cut" => "Вырезать", "Copy" => "Копировать", "Paste" => "Вставить",
        "Delete" => "Удалить", "Select All" => "Выбрать всё", "Find" => "Найти",
        "Properties" => "Свойства", "Output" => "Вывод", "Asset Manager" => "Менеджер ресурсов",
        "AI Assistant" => "ИИ-помощник", "Command Bar" => "Командная строка",
        "Documentation" => "Документация", "Tutorials" => "Уроки", "Check for Updates" => "Проверить обновления",
        "Studio Settings" => "Настройки ListStudio", "Manage Addons…" => "Управление дополнениями…",
        "Send Debug Report…" => "Отправить отчёт об ошибке…", "Open Logs Folder" => "Открыть папку журналов",
        "Start Test Session" => "Начать тестирование", "Server and Clients" => "Сервер и клиенты",
        "Device Simulator" => "Симулятор устройства", "Controller Emulator" => "Эмулятор контроллера",
        "Localization" => "Локализация", "Performance Summary" => "Сводка производительности",
        "Debug" => "Отладка", "3D" => "3D", "Audio" => "Аудио", "Collaboration" => "Совместная работа",
        "Interface language" => "Язык интерфейса",
        "Russian" => "Русский", "English" => "Английский",
        "Choose the language used by ListStudio." => "Выберите язык интерфейса ListStudio.",
        "New Experience" => "Новый проект",
        "Open a Template" => "Открыть шаблон",
        "Templates" => "Шаблоны",
        "All" => "Все",
        "Blank" => "Пустые",
        "Gameplay" => "Игровые",
        "Themed" => "Тематические",
        "Add template" => "Добавить шаблон",
        "Add a place file" => "Добавить файл проекта",
        "Reset templates" => "Сбросить шаблоны",
        "My Templates" => "Мои шаблоны",
        "Recent Places" => "Недавние проекты",
        "Open Place" => "Открыть проект",
        "Save Place" => "Сохранить проект",
        "Create a new place" => "Создать новый проект",
        "Baseplate" => "Плоская площадка",
        "Classic Baseplate" => "Классическая площадка",
        "Flat Terrain" => "Ровный ландшафт",
        "Platformer" => "Платформер",
        "Laser Tag" => "Лазертаг",
        "Classic Obby" => "Классический Obby",
        "Village" => "Деревня",
        "Castle" => "Замок",
        "Suburban" => "Пригород",
        "Pirate Island" => "Остров пиратов",
        "Starting Place" => "Стартовая локация",
        "Modern City" => "Современный город",
        "Search templates" => "Поиск шаблонов",
        "Drop a .rbxl or .rbxlx file to add it as a template" => "Перетащите файл .rbxl или .rbxlx, чтобы добавить его как шаблон",
        "Custom local templates are only available in the desktop/Android app." => "Пользовательские локальные шаблоны доступны только в приложении для ПК и Android.",
        "Sign in to Roblox to access more templates." => "Войдите в Roblox, чтобы открыть остальные шаблоны.",
        _ => s,
    }
}

pub fn show_settings(ctx: &egui::Context) {
    egui::Window::new(tr("Interface language"))
        .id(egui::Id::new("liststudio_language_settings"))
        .collapsible(false)
        .resizable(false)
        .default_width(260.0)
        .show(ctx, |ui| {
            ui.label(tr("Choose the language used by ListStudio."));
            let selected = language();
            egui::ComboBox::from_id_salt("liststudio_language_choice")
                .selected_text(selected.label())
                .width(180.0)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(selected == Language::Russian, "Русский").clicked() {
                        set_language(Language::Russian);
                    }
                    if ui.selectable_label(selected == Language::English, "English").clicked() {
                        set_language(Language::English);
                    }
                });
        });
}
