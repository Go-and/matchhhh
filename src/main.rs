fn main() {
    let number = 4;

    // Простое сопоставление с целыми числами
    match number {
        1 => println!("Один"),
        2 | 3 | 5 | 7 => println!("Простое число"),
        4..=10 => println!("Между 4 и 10"),
        _ => println!("Другое число"), // Обработка остальных случаев
    }

    // Сопоставление с извлечением данных из enum
    let msg = Message::Write(String::from("Привет"));
    match msg {
        Message::Quit => println!("Выход"),
        Message::Write(text) => println!("Текст: {}", text), // Извлекаем строку
        Message::ChangeColor(r, g, b) => println!("Цвет: {}, {}, {}", r, g, b),
    }

    // Использование охраны (guard)
    match number {
        x if x % 2 == 0 => println!("Чётное число"),
        _ => println!("Нечётное число"),
    }
}

// Пример перечисления
enum Message {
    Quit,
    Write(String),
    ChangeColor(u8, u8, u8),
}

