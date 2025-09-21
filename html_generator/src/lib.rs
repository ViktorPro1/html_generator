use std::fmt::Write;

pub extern "C" fn generate_html() -> *mut u8 {
    let items = vec!["Яблуко", "Банан", "Вишня"];
    let mut html = String::new();

    html.push_str("<!DOCTYPE html><html><head><title>Фрукти</title></head><body>");
    html.push_str("<h1>Список фруктів</h1><ul>");

    for item in items {
        write!(&mut html, "<li>{}</li>", item).unwrap();
    }

    html.push_str("</ul></body></html>");

    let boxed = html.into_boxed_str();
    let ptr = boxed.as_ptr() as *mut u8;
    std::mem::forget(boxed);
    ptr
}
