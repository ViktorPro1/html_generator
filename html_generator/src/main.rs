use std::fs::File;
use std::io::Write;

fn main() {
    let items = vec!["Яблуко", "Банан", "Вишня"];
    let mut html = String::new();

    html.push_str(r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Фрукти</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            background-color: #f5f5f5;
            margin: 40px;
        }
        h1 {
            color: #2c3e50;
        }
        ul {
            list-style-type: square;
            padding: 0;
        }
        li {
            background: #ecf0f1;
            margin: 5px 0;
            padding: 8px;
            border-radius: 5px;
        }
        button {
            margin-bottom: 20px;
            padding: 10px 15px;
            border-radius: 5px;
            border: none;
            background-color: #3498db;
            color: white;
            cursor: pointer;
        }
        button:hover {
            background-color: #2980b9;
        }
    </style>
    <script>
        function showAlert() {
            alert('Привіт! Список фруктів згенеровано.');
        }
    </script>
</head>
<body>
<h1>Список фруктів</h1>
<button onclick="showAlert()">Натисни мене</button>
<ul>
"#);

    for item in items {
        html.push_str(&format!("<li>{}</li>", item));
    }

    html.push_str("</ul></body></html>");

    let mut file = File::create("fruits.html").expect("Не можу створити файл");
    file.write_all(html.as_bytes()).expect("Не можу записати у файл");

    println!("✅ Файл fruits.html згенеровано зі стилями та кнопкою!");
}
