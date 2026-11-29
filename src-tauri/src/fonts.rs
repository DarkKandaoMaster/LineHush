use crate::model::Result;
use windows::{
    core::{w, BOOL, PCWSTR},
    Win32::Graphics::DirectWrite::{
        DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED,
    },
};

#[tauri::command]
pub async fn installed_fonts() -> Result<Vec<String>> {
    crate::blocking(|| system_font_families().map_err(|error| error.to_string())).await
}

fn system_font_families() -> windows::core::Result<Vec<String>> {
    // DirectWrite enumerates installed families, including fonts installed for the current user.
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let mut collection = None;
        factory.GetSystemFontCollection(&mut collection, true)?;
        let Some(collection) = collection else {
            return Ok(Vec::new());
        };

        let mut families = Vec::new();
        for i in 0..collection.GetFontFamilyCount() {
            let names = collection.GetFontFamily(i)?.GetFamilyNames()?;
            if names.GetCount() == 0 {
                continue;
            }
            let mut index = 0;
            for locale in [w!("zh-cn"), w!("en-us")] {
                let mut found = BOOL::default();
                names.FindLocaleName(locale, &mut index, &mut found)?;
                if found.as_bool() {
                    break;
                }
                index = 0;
            }
            let mut buffer = vec![0; names.GetStringLength(index)? as usize + 1];
            names.GetString(index, &mut buffer)?;
            let name = PCWSTR(buffer.as_ptr()).to_string()?;
            if !name.is_empty() {
                families.push(name);
            }
        }
        Ok(families)
    }
}
