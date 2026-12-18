<a id="russian"></a>

**Русский** · [English](#english)

# Участие в SafeTie Desktop

Принимаем сообщения об ошибках и запросы на слияние на русском и английском языках. Соблюдайте [правила общения](CODE_OF_CONDUCT.md#russian).

## Как сообщить о проблеме

Сначала проверьте [существующие задачи](https://github.com/Beonyst/SafeTie-Desktop/issues). Для обычной ошибки укажите версию, окружение, минимальные шаги воспроизведения, ожидаемый и фактический результат. Используйте тестовые профили и удалите личные данные из журналов. Если подозреваете уязвимость, до любой публикации прочитайте [правила безопасности](SECURITY.md#russian).

## Сборка и проверка из корня репозитория

Установите стабильную версию Rust, Clippy, rustfmt и системный компоновщик. В Linux также понадобятся BlueZ, pkg-config и заголовочные файлы D-Bus. Команды для разных дистрибутивов приведены в [README](README.md#russian).

```sh
cargo fetch --locked
cargo xtask
cargo build --locked --release -p desktop
```

Отдельно укажите результаты тестов с имитацией соединения и проверок Bluetooth на реальных устройствах. Для работы фоновой службы требуется Linux.

## Как предложить изменение

Создайте ветку от `main`. Посвятите запрос на слияние одной задаче и по возможности добавьте регрессионные тесты. Перечислите выполненные проверки и укажите, что осталось непроверенным. Если меняете форматы QR-кодов, UUID или протокол Bluetooth, опишите совместимость с [SafeTie Mobile](https://github.com/Beonyst/SafeTie-Mobile) и способ её проверки.

---

<a id="english"></a>

[Русский](#russian) · **English**

# Contributing to SafeTie Desktop

Reports and pull requests in English or Russian are welcome. Follow the [code of conduct](CODE_OF_CONDUCT.md#english).

## Report a problem

Check [existing issues](https://github.com/Beonyst/SafeTie-Desktop/issues) first. For an ordinary bug, include the version, environment, minimal steps and expected and actual results. Use test profiles and redact logs. For suspected vulnerabilities, follow [SECURITY.md](SECURITY.md#english) before posting anything publicly.

## Build and check from the repository root

Install stable Rust, Clippy, rustfmt and a system linker. On Linux, install BlueZ, pkg-config and D-Bus development headers. See the [README](README.md#english) for distribution-specific commands.

```sh
cargo fetch --locked
cargo xtask
cargo build --locked --release -p desktop
```

Distinguish mock tests from physical Bluetooth sessions. The daemon requires Linux.

## Submit a change

Branch from `main`, keep the pull request focused and include regression tests where practical. List the checks you ran and any gaps. For changes to QR formats, UUIDs or the Bluetooth protocol, describe compatibility with [SafeTie Mobile](https://github.com/Beonyst/SafeTie-Mobile) and how you tested it.
