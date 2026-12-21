# NATI · архиватор для Windows, Linux и Android

[Android 1.0.21.12.26.6.beta](https://github.com/SlavTim998/NATI/releases/tag/v1.0.21.12.26.6.beta) · [Windows и Linux 1.0.20.12.26.5.beta](https://github.com/SlavTim998/NATI/releases/tag/v1.0.20.12.26.5.beta)

| Платформа | Скачать | Требования |
| --- | --- | --- |
| Android | [APK](https://github.com/SlavTim998/NATI/releases/download/v1.0.21.12.26.6.beta/NATI-Android-1.0.21.12.26.6.beta.apk) | Android 8.0+, ARM64 или x86-64 |
| Windows | [EXE](https://github.com/SlavTim998/NATI/releases/download/v1.0.20.12.26.5.beta/NATI-Setup-1.0.20.12.26.5.beta-x64.exe) | Windows 10/11 x64, OpenGL, установщик без подписи |
| Linux | [DEB](https://github.com/SlavTim998/NATI/releases/download/v1.0.20.12.26.5.beta/NATI-Linux-1.0.20.12.26.5.beta-x64.deb) · [TAR.GZ](https://github.com/SlavTim998/NATI/releases/download/v1.0.20.12.26.5.beta/NATI-Linux-1.0.20.12.26.5.beta-x64.tar.gz) | x86-64, для окна glibc 2.39+, в комплекте статическая CLI |

[Инструкция для Android](android/README.md) · [Пример архива](linux/NATI-demo.nati) · [Сайт для DirectAdmin](site/)

Мобильная бета создаёт архивы из выбранных файлов, проверяет их, показывает список и извлекает всё в новую папку. Подпись APK проверена. Интерфейс на телефоне пока не тестировался. Сохраните оригиналы до сверки результата.

Архиватор на Rust для Linux и Windows x64. Формат .nati v3 использует общий поток LZMA2 с проверкой SHA-256. Чтение v2 сохранено. ZIP, RAR, пароли и выборочное извлечение не поддерживаются.

## Изменения

- Linux получает графическое приложение, статическую консольную утилиту, пакет DEB и переносимый архив. Примеры команд есть в [linux/README.txt](linux/README.txt).
- Программа принимает несколько путей за один запуск. Один файл .nati открывается для просмотра.
- Поиск фильтрует список. Кнопка «Распаковать всё» явно показывает, что будут восстановлены все файлы.
- Проверка имён до записи учитывает регистр Windows и длину компонента пути. Отмена проверяется также перед сохранением результата.

## Сборка

Использовался Rust 1.89.0. При первой сборке нужен интернет для загрузки зависимостей.

На Linux x86-64 с GNU, компилятором C и pkg-config выполните из корня проекта

```sh
cargo test --locked --release
cargo build --locked --release
rustup target add x86_64-unknown-linux-musl
cargo build --release --locked --no-default-features --target x86_64-unknown-linux-musl
bash linux/package.sh
```

Пакеты появятся в dist. Нужны tar, gzip и dpkg-deb. Сборка для распространения рассчитана на glibc 2.39. При пересборке проверьте версию требуемой glibc и зависимости в linux/package.sh.

Windows x64 требует Rust, линкер, rc.exe или windres и NSIS 3 в PATH. Запустите Build-Setup.bat, результат будет в installer. Инструкция пользователя находится в installer/NATI-Help.txt. Скрипт не подписывает установщик.

## Перед публикацией

Проверьте установку, открытие NATI-demo.nati, диалоги выбора файлов, перетаскивание и удаление на чистых системах обеих платформ. Установщик Windows не подписан. После подписи обновите контрольные суммы. Сохраняйте оригиналы до проверки распаковки. Сообщения об ошибках принимаются на https://github.com/SlavTim998/NATI/issues. Укажите версию программы, систему и шаги воспроизведения без личных файлов.
