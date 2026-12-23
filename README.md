# SafeTie Desktop

[![Latest release](https://img.shields.io/github/v/release/Beonyst/SafeTie-Desktop)](https://github.com/Beonyst/SafeTie-Desktop/releases/latest)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-167D87)
![Status](https://img.shields.io/badge/status-prototype-B45309)

<a id="russian"></a>

**Русский** · [English](#english)

[Участие в проекте](CONTRIBUTING.md#russian) · [Правила общения](CODE_OF_CONDUCT.md#russian) · [Безопасность](SECURITY.md#russian) · [Лицензия MITNC-1.0](LICENSE.md#russian)

Экспериментальный офлайн-мессенджер на Rust 2024. В сети нет серверов, аккаунтов или IP-транспорта. Linux-демон устанавливает короткие сеансы с известными устройствами. Если Алиса и Вера были представлены друг другу раньше, Борис может доставить сообщение при двух отдельных встречах. Ему нужны собственные контакты с обеими сторонами.

**Статус** — прототип для испытаний. Протокол собственной разработки. До аудита и аппаратных испытаний не используйте его для чувствительной переписки.

## Приложение SafeTie

Запустите **dist/SafeTie-0.5.10.exe** в Windows x64. Установка Rust для запуска готовой сборки не требуется. Для сборки интерфейса из исходников выполните `cargo build --locked --release -p desktop`. Cargo создаст `target/release/desktop.exe` в Windows или `target/release/desktop` в Linux. Цветовая схема переключается в профиле и сохраняется локально.

1. Введите имя и дважды пароль. В Linux введите также публичный адрес адаптера из `bluetoothctl show`.
2. Нажмите «Мой QR». Обменяйтесь кодами лично. В разделе «Добавить контакт» выберите или перетащите PNG, сверьте имя и отпечаток с устройством собеседника и подтвердите добавление. Камера в приложение не встроена.
3. Выберите контакт, напишите сообщение и нажмите Enter. У каждого диалога отдельный черновик в памяти. Метка «В очереди» не подтверждает доставку. Время в переписке указано в UTC.
4. «Заблокировать» завершает фоновую работу и сбрасывает состояние интерфейса. Черновики не сохраняются. Очередь и история сохраняются до истечения семидневного срока. Просроченные данные удаляются при следующей обработке очереди.

## Аватар в чате в 0.5.10

В личном чате рядом с именем собеседника отображается его аватар. Если фотографии нет, видна первая буква имени. Нажмите на аватар или имя, чтобы открыть карточку. При следующем прямом обмене фотография в шапке обновится, даже если новых сообщений нет.

## Карточки контактов в 0.5.9

Для просмотра откройте личный чат и нажмите на имя вверху. Карточка показывает последнее полученное описание и аватар, даже когда собеседник вне зоны Bluetooth. Если карточка была открыта во время обмена, откройте её заново.

Для публикации откройте «Профиль», отметьте «Показывать аватар и описание моим контактам» и нажмите «Сохранить профиль». Изначально показ выключен, в том числе после обновления с 0.5.8. Данные получают все ваши контакты с поддержкой функции при следующем прямом зашифрованном обмене после знакомства. Через посредников карточки не передаются.

Чтобы скрыть профиль, снимите флажок и сохраните изменения. При следующем прямом обмене приложение собеседника очистит карточку. Пока обмен не состоялся, прежняя копия остаётся доступной. Удаление контакта очищает его карточку на вашем устройстве и не отзывает ваши данные на чужом. Сохранённые отдельно копии отозвать невозможно.

## Реакции и профиль в 0.5.8

Обновите оба устройства. В личном или групповом чате удерживайте сообщение или вложение, затем выберите 🔥, ❤️, 😱, 🤯 или 💔. На компьютере удерживайте левую кнопку мыши полсекунды. Повторный выбор снимает реакцию. На одно сообщение каждый участник может поставить до двух разных реакций. На старых сообщениях без идентификатора меню недоступно.

Реакции передаются при обычном обмене Bluetooth и занимают место в очереди. Каждое изменение содержит полный набор реакций автора и порядковый номер. Получатель проверяет подпись, участие в беседе и лимит, затем учитывает последнее состояние. Истечение срока сообщения скрывает и его реакции.

В разделе «Профиль» можно сохранить описание до 160 символов и выбрать JPEG или PNG до 8 МиБ. Приложение вырезает квадрат из центра фотографии и сохраняет миниатюру до 192 × 192 пикселей. Выбор или удаление аватара также сохраняет текущее описание. Данные хранятся локально в зашифрованной базе, не входят в QR и передаются контактам только при включённом показе.

## Порядок сообщений в 0.5.7

SafeTie сохраняет порядок новых сообщений и вложений каждого отправителя в чате, даже если они пришли вразнобой. Для этого обновите оба устройства. У старых сообщений нет порядкового номера, поэтому восстановить их исходную последовательность нельзя.

## Обмен после больших вложений в 0.5.6

Обновите оба устройства. Список из 4096 конвертов передаётся по 128 записей за страницу. После приёма всех страниц устройство может передать ответы и квитанции. Сохранённые сообщения в очереди участвуют в следующем обмене до истечения их срока.

## Чаты и файлы в SafeTie 0.5.0

Обновите всех участников до 0.5.0. В списке диалогов нажмите «Создать чат», введите название и отметьте от двух до пяти контактов. Каждый участник должен заранее добавить остальных, чтобы принимать и отправлять сообщения всей группе. Нажмите на имя в шапке переписки, чтобы увидеть отпечаток контакта или список участников.

Группа имеет фиксированный состав. Для каждого участника формируется отдельная зашифрованная копия. «Доставлено» означает, что подтверждения пришли от всех адресатов для всех частей сообщения. Группа видна, пока в истории есть её сообщения. После семи дней без сообщений она исчезает вместе с историей.

В личной и групповой переписке можно отправить файл до 1 МиБ. Нажмите «Файл» в Windows или «+» у поля ввода на Android. При обрыве связи недостающие части запрашиваются при следующей встрече. «Сохранить файл» доступно после сборки и проверки хеша. Файлы занимают место в общей очереди из 4096 конвертов. При нехватке места отправка отклоняется целиком.

## Вход через Windows Hello

После входа по паролю откройте «Профиль» → «Включить вход через Windows Hello» и подтвердите действие. Windows выбирает доступный способ проверки, включая отпечаток пальца, лицо или PIN. Приложение не получает биометрические образцы. Отключить вход можно в том же разделе. На Linux и в командной строке используется пароль.

Windows Hello подтверждает вход в приложении. Соседний с базой файл с суффиксом `.safetie-hello` содержит копию ключа, защищённую Windows для текущей учётной записи (`LOCAL=user`). Другой процесс с правами этого пользователя может расшифровать копию независимо от окна Hello. Если это неприемлемо, оставьте функцию выключенной. Отключение функции или удаление профиля в приложении удаляет файл.

## Обновление истории

При первом открытии загружается локальная история. После фиксации транзакции Rust читает из базы только новые и изменённые строки. Кэш открыт на время сеанса. Изменение статуса или состава частей файла обновляет только соответствующее сообщение.

## Фоновая работа в Windows

После входа крестик сворачивает окно в трей. Щелчок по значку открывает окно, правой кнопкой доступно «Завершить работу». Профиль в трее остаётся открытым. Уведомления Windows не содержат имя и текст. В профиле снимите флажок «При закрытии сворачивать в трей», чтобы крестик завершал работу приложения.

## Доставка

- «В очереди» — сообщение сохранено на устройстве.
- «Отправлено» — приложение записало сообщение в канал связи с контактом. Это может быть посредник.
- «Доставлено» — вернулась подписанная квитанция от устройства адресата. Она подтверждает сохранение сообщения. Подтверждение может прийти при следующем обмене или через посредника.
- «Нет подтверждения» — старая запись без сведений об отправке.

Для квитанций обновите оба устройства до 0.3.2. Уже полученные до обновления сообщения не создают квитанции задним числом. Квитанции зашифрованы, занимают место в общей очереди и истекают вместе с сообщением.

После закрытия приложения отправителя доставку может продолжить общий контакт, если он уже сохранил копию и успеет встретиться с адресатом до истечения срока. Если копия осталась только у отправителя, ему нужно снова открыть профиль для обмена.

## Знакомство и автоматическая доставка

Тестовая сборка Android использует пакет `org.safetie.preview`. При совпадении подписи установите обновление поверх предыдущей версии, сохранив профиль.

1. Включите Bluetooth, откройте приложения и разрешите доступ к ближайшим устройствам. Android до версии 12 также требует разрешение на местоположение для поиска. Предварительное сопряжение в настройках не требуется.
2. На одном телефоне откройте «Профиль» → «Мой QR и код встречи». Разрешите видимость на две минуты. Показывайте код только при личной встрече. Для связи с Windows код показывает телефон.
3. На другом устройстве нажмите «+ Контакт» или «Добавить контакт», введите 24 символа кода и выберите телефон из списка найденных. Можно вместо ввода импортировать изображение QR, сверить отпечаток и выбрать телефон. QR остаётся действительным для последующих открытых окон знакомства, поэтому не публикуйте его. Экспорт на Android создаёт изображение PNG.
4. После успешного обмена карточки сохранятся с обеих сторон. Инициатор запоминает адрес в зашифрованном хранилище и автоматически обходит контакты с известными адресами. Если был импортирован только файл, связь нужно закончить при встрече. Для контактов из предыдущей версии один раз повторите знакомство по коду.
5. Нажмите «Отправить». Обмен с доступными соседями идёт автоматически при открытых профилях. При отсутствии адресата очередь передаётся через общие контакты с настроенными маршрутами. Для проверки A → B → C познакомьте A с C заранее, затем проведите встречи A с B и B с C. Ретранслятор хранит шифротекст. Квитанций прочтения нет.

### Устройства и ограничения

- Android использует RFCOMM без обязательного системного сопряжения. Радиосоединение устанавливается на время встречи. BTP проверяет подписи и подтверждает гибридный ключ. Объявление общей службы SafeTie наблюдаемо. На отдельных устройствах возможны системные запросы и ограничения драйверов.
- Android принимает соединения и сам инициирует обмен. Windows работает как клиент Android через WinRT. Windows ↔ Windows отсутствует. Linux BLE L2CAP использует отдельный транспорт.
- Автообмен работает, пока приложение открыто и профиль разблокирован. Android поддерживает фоновый обмен. При удалении профиля удаляются ключи, очередь и локальная переписка. Экспортированные PNG и данные на других устройствах остаются. Изменять имя после создания пока нельзя, оно связано с отпечатком карточки.
- Программный обмен проверен через JNI. Физическое обнаружение и обмен на разных радиомодулях ещё требуют проверки.

## Профиль

Хранилище по умолчанию — `%LOCALAPPDATA%\SafeTie\profile.redb` в Windows и `$XDG_DATA_HOME/SafeTie/profile.redb` в Linux (обычно `~/.local/share/SafeTie/profile.redb`). Если профиль прежней версии Ryadom существует и у SafeTie ещё нет своего файла, используется прежний файл без переноса. Для другого профиля передайте путь первым аргументом. Одновременно файл открывает один процесс. Перед переходом к CLI завершите работу через трей или заблокируйте профиль.

Используется [redb](https://docs.rs/redb/3.1.3/redb/), встроенная транзакционная БД на Rust. Отдельные таблицы содержат профиль, контакты, конверты и локальную историю. Добавление и удаление конверта и локальной копии выполняются одной транзакцией. Ретранслятор не получает копии текста. Автоматического переноса старых форматов базы нет. Сохраните старый файл отдельно и используйте новый путь для redb. При создании нового профиля потребуется повторный обмен QR.

Интерфейс реализован на Rust и egui. Он связывается с рабочим потоком через команды и события.


## Архитектура

```mermaid
flowchart TD
  UI[desktop · egui] --> D[daemon · Tokio CLI]
  D --> I[identity · QR и контакты]
  D --> S[sync · очередь и ретрансляция]
  S --> V[storage · redb и AEAD]
  V --> I
  S --> P[protocol-btp · сеансы и теги]
  P --> T[transport-api · Link и Mock]
  B[transport-bluetooth · BlueZ LE L2CAP] --> T
  D --> B
  I --> C[crypto · ML-DSA и гибридный KEX]
  P --> C
  S --> C
  V --> C
```

Исходники находятся в `crates/<имя>/src`. В `xtask` собран сценарий проверок. В Desktop один вызов WinRT для Windows Hello требует unsafe с дескриптором окна eframe. В основных библиотеках unsafe запрещён. Ошибки библиотек проходят через `crypto::Error`, CLI использует anyhow. redb, Argon2 и тяжёлые криптографические операции вынесены в блокирующие задачи Tokio. Логи tracing пишутся в stderr. Команды просмотра контактов и сообщений намеренно выводят данные в stdout.

## Сборка

Нужны стабильный Rust с Cargo, rustfmt и Clippy, системный компоновщик. Для Linux нужны также BlueZ, D-Bus и pkg-config. На Debian/Ubuntu установите зависимости в среде разработки.

```sh
sudo apt install build-essential pkg-config libdbus-1-dev bluez
rustup component add clippy rustfmt
cargo fetch --locked
cargo xtask
cargo build --locked --release --workspace
```

После загрузки зависимостей можно задать `CARGO_NET_OFFLINE=true`. Готовый бинарник работает без интернета. На Windows с MSVC доступны локальные команды, тесты, Mock и автообмен по RFCOMM в GUI. Для `run` нужен Linux. Сценарий `cargo xtask` использует отдельный каталог для своего исполняемого файла. Эквивалентные проверки вручную в sh:

```sh
export RUSTFLAGS="-D warnings"
cargo fmt --all -- --check
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

В PowerShell переменная задаётся командой `$env:RUSTFLAGS = "-D warnings"`. Зафиксированные версии приведены в Cargo.lock. Проверочные сценарии включают согласование секрета, искажение AEAD, QR, неверный пароль, перезапуск процесса, окно тегов, ротацию, потерю, перестановку и повтор записей, отказ чужой идентичности с известным адресом и обмен через три узла.

## Два устройства с Linux BLE

1. На каждом устройстве включите адаптер по умолчанию. Проверьте его публичный адрес через `bluetoothctl show`. Нужны одновременные LE-сканирование и реклама, доступ к системной шине BlueZ и поддержка LE CoC. Подставьте **свой** адрес и имя. Храните БД и QR в приватном локальном каталоге вне облачной синхронизации.

```sh
umask 077
BIN="$PWD/target/release/daemon"
mkdir -p "$HOME/.local/share/pqbm"
cd "$HOME/.local/share/pqbm"
"$BIN" local.redb init Алиса 02:00:00:00:00:01
"$BIN" local.redb id
"$BIN" local.redb qr my.png
```

Каждая локальная команда с доступом к БД запрашивает пароль без эха, минимум 12 байтов. Выберите длинную уникальную парольную фразу. Восстановления пароля нет. При перенаправленном stdin первая строка читается как пароль. Не передавайте его в аргументах. Повторный init открывает существующую идентичность. Для другой идентичности нужен новый файл.

2. При личной встрече покажите друг другу QR и сохраните снимок чужого кода как `peer.png`. Нужен чёткий PNG до 4096 × 4096 с одним кодом и белой рамкой. Сканирование работает с файлом, захват камеры выполняется отдельно. QR бинарный, содержит токен для маскировки рукопожатия. Не публикуйте его. Сохраните исходные байты, перевод кода в текст их повредит.

```sh
"$BIN" local.redb scan peer.png
"$BIN" local.redb add peer.png "$PEER_FINGERPRINT"
"$BIN" local.redb list
```

Сравните имя, `id` и `fingerprint` с выводом **id на устройстве собеседника**. В PEER_FINGERPRINT укажите 64 шестнадцатеричных символа после `fingerprint=` с того устройства. Отпечаток покрывает всю карточку, включая оба ключа и адрес. ID равен SHA-256 ключа подписи. Повторите в обратную сторону. Файл можно скопировать удалённо, поэтому программа сама по себе не доказывает физическую встречу. Владение закрытыми ключами подписи проверяется при сеансе.

3. Задайте PEER_ID по полю `id=` из списка. После команды send введите одну строку текста и нажмите Enter. Запустите run на обоих устройствах. Завершение по Ctrl+C. Перед выполнением других CLI-команд с этой базой остановите run.

```sh
"$BIN" local.redb send "$PEER_ID"
"$BIN" local.redb run
"$BIN" local.redb inbox
"$BIN" local.redb remove "$PEER_ID"
```

Для проверки ретрансляции добавьте третий узел, попарно обменяйтесь QR. После постановки письма в очередь сначала запустите только отправителя и ретранслятор. Дождитесь `sync complete`, остановите отправителя и включите получателя. Проверьте inbox на ретрансляторе и получателе. Повторная встреча не должна создавать дубликаты.

## Формат и модель защиты

- Транспорт `org.example.bluetooth`, максимальная латентность 30 000 мс, частный динамический PSM 0x0081. Устройство с меньшим адресом инициирует соединение. [bluer](https://docs.rs/bluer/0.17.4/bluer/l2cap/) предоставляет пакетный L2CAP. Плагин разбивает записи по MTU. Адрес служит фильтром кандидатов. ОС может принять радиосоединение до проверки адреса. Доступ к синхронизации появляется после BTP. Список обновляется каждые 8 секунд в ожидании, перед рукопожатием контакт проверяется повторно. Удаление не отзывает уже доставленные копии или активный сеанс.
- В QR входят ключ ML-DSA-44, X25519 и ML-KEM-768, имя до 64 байтов, метаданные и токен. Упорядоченная пара карточек задаёт ключ маскировки первых двух сообщений. Инициатор подписывает контекст с отпечатками и свежую пару публичных ключей. Ответчик подписывает тот же контекст, предложение и ответ. HKDF-SHA256 объединяет оба секрета с хешем обмена. Нулевой результат DH отклоняется. Обе стороны подтверждают ключи через AEAD до обмена данными.
- Направления имеют разные ключи. Полезная нагрузка приложения дополнена до фиксированной записи 8192 байта, включая 16-байтный псевдослучайный тег, случайный nonce XChaCha20-Poly1305 и аутентификатор. Окно допускает 64 позиции вперёд и хранит маску последних 64. Оно сдвигается только после проверки AEAD. Сравнения тегов и отпечатков используют subtle. Постоянное время всех операций на всех процессорах не подтверждено.
- Каждая встреча создаёт новые эфемерные ключи. В долгом сеансе отправитель обновляет цепочку при первой отправке спустя 24 часа по монотонным часам. Приёмник распознаёт следующую эпоху, допускает поздние записи старой до 30 секунд и очищает старое состояние при следующем чтении. Сверка настенных часов для BTP не нужна. Демон ограничивает встречу 30 секундами. Размеры рукопожатия, время, BLE-реклама и адреса наблюдаемы. Полная неотличимость трафика от шума не доказана.
- Для офлайн-доставки отдельная гибридная инкапсуляция идёт на долговременные ключи адресата. Подпись привязывает автора, текст, адресата, срок и ответ KEM. Ретранслятор видит идентификатор получателя, срок и размер, хранит непрозрачный конверт. **Компрометация долговременного секрета получателя позволит прочитать сохранённые конверты.** Прямая секретность транспортного сеанса этого не предотвращает.
- Узлы обмениваются страницами до 128 SHA-256 и запрашивают отсутствующие чанки. При обрыве повторяют инвентаризацию. Синхронизация ожидает упорядоченный надёжный канал, BTP самостоятельно не повторяет потерянные записи. Все контакты могут ретранслировать. До 256 контактов, 4096 чанков и 4096 байтов текста на письмо. Срок 7 суток, допустимое опережение часов 5 минут. Просроченные записи удаляются при обращении к очереди, включая входящие. Подтверждений прочтения нет.
- redb хранит зашифрованные записи и производные индексы. Ключ получается через Argon2id со случайной солью. Схема, число записей и размеры видимы. Шифруются значения записей. От удаления, отката файла или чтения памяти разблокированного процесса защиты нет. Zeroizing применяется к основным секретам, полное стирание всех временных копий не гарантируется.

## Выбор PQC и дальнейшие шаги

Использованы [fips203](https://docs.rs/fips203/0.4.3/fips203/) и [fips204](https://docs.rs/fips204/) с прямым Rust API. Они позволяют восстановить ключи из отдельных производных seed и явно выбрать параметры. [dcrypt](https://docs.rs/dcrypt/latest/dcrypt/) и [rustpq](https://docs.rs/rustpq/latest/rustpq/) предоставляют более широкие наборы конструкций. Здесь выбран узкий набор примитивов. Цена решения — собственный гибридный combiner и протокол требуют независимой проверки. PQClean через FFI добавил бы нативную сборку криптографии и границу unsafe. В Linux для BlueZ используется нативный D-Bus. Обозначение FIPS в названии крейта не означает сертификацию приложения.

До выпуска нужны следующие работы.

1. Независимый аудит обмена, разделения ключей и метаданных, тестовые векторы, fuzzing декодеров и проверка побочных каналов. Для прямой секретности отложенных писем нужны одноразовые предварительно согласованные ключи.
2. Испытания нескольких адаптеров BlueZ с обрывами, сменой MTU, ограничениями контроллера и повторной рекламой. Сейчас поддерживаются только стабильные публичные адреса. Токен QR общий для контактов одной идентичности.
3. Квоты по соседям, справедливое распределение времени между направлениями, противодействие заполнению очереди и вытеснению сообщений. При большом backlog и медленном BLE обратное направление может ждать нескольких встреч.
4. Аппаратное хранилище ключей, смена пароля, отзыв карточек, поддержка адресов с приватностью и дополнительный транспорт Wi-Fi Direct.

---

## English

[Русский](#russian) · **English**

[Contributing](CONTRIBUTING.md#english) · [Code of conduct](CODE_OF_CONDUCT.md#english) · [Security](SECURITY.md#english) · [MITNC-1.0 License](LICENSE.md#english)

SafeTie Desktop is an experimental offline messenger built with Rust 2024. The network runs without servers, accounts, or IP transport. The Linux daemon opens short sessions with known devices. If Alice and Vera have already exchanged contact cards, Boris can carry a message between them over two separate encounters. He must have both of them in his contacts.

**Status** — This prototype uses a custom protocol. Use test data only until the protocol has undergone independent review and hardware testing.

## Getting started with SafeTie

On Windows x64, run **dist/SafeTie-0.5.10.exe**. The prebuilt app runs without a Rust installation. To build the graphical interface from source, run `cargo build --locked --release -p desktop`. Cargo produces `target/release/desktop.exe` on Windows or `target/release/desktop` on Linux. You can change the color scheme in **Profile**. SafeTie saves your choice locally.

1. Enter your name and type your password twice. On Linux, also enter the adapter’s public address from `bluetoothctl show`.
2. Select **My QR** and exchange codes in person. Under **Add contact**, select or drag in the PNG. Compare the name and fingerprint with those on the other person’s device, then confirm. The desktop app has no built-in camera scanner.
3. Choose a contact, type your message, and press Enter. Each conversation has its own in-memory draft. **Queued** means delivery is still unconfirmed. Chat timestamps use UTC.
4. **Lock** stops background activity, resets the interface, and discards drafts. The queue and chat history have a seven-day retention period. SafeTie removes expired data the next time it processes the queue.

## Avatars in chat headers in 0.5.10

In a direct chat, the other person’s avatar appears next to their name. If there’s no photo, you’ll see their first initial. Select the avatar or name to open the contact card. The photo updates at the next direct exchange, even if neither of you sends a message.

## Contact cards in 0.5.9

Open a direct chat and select the name at the top. The card shows the last bio and avatar you received, even when the person is out of Bluetooth range. If the card was open during an exchange, reopen it to see the changes.

To share your profile, go to **Profile**, select **Show my avatar and bio to my contacts**, and choose **Save profile**. Sharing is off by default, including after an upgrade from 0.5.8. Each contact with a compatible version receives your profile during your next direct encrypted exchange after you connect for the first time. Relays never forward profile cards.

To hide your profile, clear the checkbox and save. Each contact’s app clears your shared details at the next direct exchange. Until then, the previous copy remains available. Removing a contact clears their card from your device. Your data stays on their device. You cannot revoke copies they saved separately.

## Reactions and profiles in 0.5.8

Update both devices. In a direct or group chat, press and hold a message or attachment, then choose 🔥, ❤️, 😱, 🤯, or 💔. On a computer, hold the left mouse button for half a second. Choose the same reaction again to remove it. Each person can add up to two different reactions per message. Older messages without an ID have no reaction menu.

Reactions travel during regular Bluetooth exchanges and take up queue space. Each update contains the sender’s complete set of reactions for that message and a sequence number. The recipient checks the signature, conversation membership, and reaction limit, then applies the latest update. Reactions disappear when the message expires.

In **Profile**, enter a bio of up to 160 characters and choose a JPEG or PNG of up to 8 MiB. SafeTie crops a square from the center and saves a thumbnail of up to 192 × 192 pixels. Choosing or removing an avatar also saves your current bio. SafeTie stores these details in the encrypted local database, excludes them from the QR code, and sends them to contacts only when sharing is enabled.

## Message order in 0.5.7

Update both devices to preserve the order of each sender’s new messages and attachments, even when they arrive out of order. Older messages have no sequence numbers, so SafeTie cannot reconstruct their original order.

## Sync after large attachments in 0.5.6

Update both devices. SafeTie sends an inventory of up to 4,096 envelopes in pages of 128 entries. After receiving all pages, the device can send replies and receipts. Queued messages remain available for subsequent exchanges until they expire.

## Group chats and files in 0.5.0

Everyone needs version 0.5.0 or later. In the conversation list, select **Create chat**, enter a name, and choose two to five contacts. Each participant must first add everyone else to send messages to and receive messages from the entire group. Select the name in the chat header to see a contact’s fingerprint or the group’s member list.

Group membership is fixed. SafeTie encrypts a separate copy for each recipient. **Delivered** means that every recipient has acknowledged every part of the message. A group stays visible while its messages remain in local history. After seven days without messages, the group disappears along with that history.

You can send files of up to 1 MiB in direct and group chats. Select **File** on Windows or **+** next to the message field on Android. If the connection drops, SafeTie requests missing parts at the next encounter. **Save file** becomes available after SafeTie assembles the file and verifies its hash. Files share the queue’s 4,096 envelope slots. If there isn’t enough room, SafeTie rejects the entire transfer.

## Signing in with Windows Hello

After signing in with your password, open **Profile → Enable Windows Hello sign-in** and confirm. Windows selects an available method such as fingerprint, face recognition, or PIN. SafeTie never receives biometric samples. You can turn the feature off in the same section. Linux and the command line use a password.

Windows Hello confirms sign-in within the app. A file next to the database with the suffix `.safetie-hello` holds a copy of the key protected by Windows for the current account (`LOCAL=user`). **Another process running as the same user can decrypt that copy without going through the Hello prompt.** Leave this feature off if that risk is unacceptable. Disabling it or deleting your profile in the app removes the file.

## Chat history updates

SafeTie loads local history when you first open it. After each transaction commits, Rust reads only new and changed rows from the database. The cache lasts for the session. A change to delivery status or to the available parts of a file updates only the affected message.

## Running in the background on Windows

After sign-in, the close button minimizes SafeTie to the system tray. Click the tray icon to reopen the window or right-click it and select **Quit**. Your profile stays unlocked in the tray. Windows notifications hide the sender’s name and message text. To quit when you close the window, clear **Minimize to tray on close** in **Profile**.

## Delivery status

- **Queued** means the device has saved the message locally.
- **Sent** means SafeTie has written the message to a connection with a contact. That contact may be a relay.
- **Delivered** means the recipient’s device has returned a signed receipt confirming that it saved the message. The receipt may arrive during a later exchange or through a relay.
- **No confirmation** marks a legacy entry with no sending status.

Receipts require version 0.3.2 or later on both devices. Messages received before the upgrade do not generate receipts retroactively. Receipts are encrypted, use space in the shared queue, and expire with the message.

A mutual contact can continue delivery after the sender closes the app if that contact already has a copy and meets the recipient before it expires. If the sender holds the only copy, the sender must reopen their profile to resume the exchange.

## Adding contacts and automatic delivery

The Android test build uses the package name `org.safetie.preview`. If the signing certificates match, install the update over the previous version to keep your profile.

1. Turn on Bluetooth, open both apps, and grant access to nearby devices. Android versions earlier than 12 also require location permission for discovery. You can skip pairing in system settings.
2. On one phone, open **Profile → My QR and meeting code**. Allow the phone to be discoverable for two minutes. Show the code only in person. When connecting to Windows, the phone displays the code.
3. On the other device, select **+ Contact** or **Add contact**, enter the 24-character code, and choose the phone from the discovery list. Alternatively, import the QR image, verify the fingerprint, and select the phone. The QR code remains valid for future discovery windows, so keep it private. Android exports it as a PNG.
4. After a successful exchange, both devices save each other’s cards. The initiating device stores the address in encrypted storage and automatically tries contacts with known addresses. If you only imported a file, finish connecting in person. For contacts from the previous version, repeat the code exchange once.
5. Select **Send**. Nearby devices exchange data automatically while their profiles are open. If the recipient is unavailable, mutual contacts with configured routes can forward queued messages. To test A → B → C, introduce A and C first, then bring A and B together, followed by B and C. The relay stores ciphertext. SafeTie has no read receipts.

### Device support and limitations

- Android uses RFCOMM and can connect without system pairing. The radio link lasts for the encounter. BTP verifies signatures and confirms the hybrid key. Nearby observers can detect the shared SafeTie service advertisement. Some devices may display system prompts or impose driver restrictions.
- Android can initiate and accept connections. Windows uses WinRT to connect as a client to Android. Direct Windows-to-Windows connections are unsupported. Linux uses a separate BLE L2CAP transport.
- Automatic sync runs while the app is open and the profile is unlocked. Android also supports background sync. Deleting a profile removes its keys, queue, and local history. Exported PNGs and data on other devices remain. You cannot change your name after profile creation because it is bound to the card fingerprint.
- Software tests cover exchanges over JNI. Discovery and transfers across different physical Bluetooth radios still need testing.

## Profile storage

The default path is `%LOCALAPPDATA%\SafeTie\profile.redb` on Windows and `$XDG_DATA_HOME/SafeTie/profile.redb` on Linux (usually `~/.local/share/SafeTie/profile.redb`). If an older Ryadom profile exists and SafeTie has no database yet, SafeTie uses the original file in place. To use another profile, pass its path as the first argument. Only one process can open a file at a time. Before switching to the CLI, quit from the tray or lock the profile.

SafeTie uses [redb](https://docs.rs/redb/3.1.3/redb/), an embedded transactional database written in Rust. Separate tables hold the profile, contacts, envelopes, and local history. SafeTie adds or removes an envelope and its local copy in a single transaction. Relays receive no plaintext copy. Older database formats have no automatic migration. Keep the old file separately and choose a new path for redb. Creating a new profile requires exchanging QR codes again.

The desktop interface uses Rust and egui. It communicates with a worker thread through commands and events.

## Architecture

```mermaid
flowchart TD
  UI[desktop · egui] --> D[daemon · Tokio CLI]
  D --> I[identity · QR and contacts]
  D --> S[sync · queue and relaying]
  S --> V[storage · redb and AEAD]
  V --> I
  S --> P[protocol-btp · sessions and tags]
  P --> T[transport-api · Link and Mock]
  B[transport-bluetooth · BlueZ LE L2CAP] --> T
  D --> B
  I --> C[crypto · ML-DSA and hybrid KEX]
  P --> C
  S --> C
  V --> C
```

Source files live in `crates/<name>/src`. The `xtask` crate runs the project checks. On Desktop, one Windows Hello call through WinRT needs `unsafe` to use the eframe window handle. Core libraries forbid `unsafe`. Libraries report errors through `crypto::Error`, while the CLI uses `anyhow`. Tokio runs redb, Argon2, and expensive cryptographic operations in blocking tasks. Tracing logs go to stderr. Commands that display contacts and messages intentionally print their results to stdout.

## Building from source

Install stable Rust with Cargo, rustfmt, Clippy, and a system linker. Linux also requires BlueZ, D-Bus, and pkg-config. On Debian or Ubuntu, run the following commands in your development environment.

```sh
sudo apt install build-essential pkg-config libdbus-1-dev bluez
rustup component add clippy rustfmt
cargo fetch --locked
cargo xtask
cargo build --locked --release --workspace
```

After fetching dependencies, you can set `CARGO_NET_OFFLINE=true`. The compiled application works offline. Windows with MSVC supports local commands, tests, Mock, and automatic RFCOMM sync in the GUI. The `run` command requires Linux. The `cargo xtask` script uses a separate directory for its own executable. To run the equivalent checks manually in a POSIX shell, use these commands.

```sh
export RUSTFLAGS="-D warnings"
cargo fmt --all -- --check
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

In PowerShell, set the variable with `$env:RUSTFLAGS = "-D warnings"`. The file `Cargo.lock` pins dependency versions. Tests cover shared secret agreement, AEAD tampering, QR codes, incorrect passwords, process restarts, the tag window, key rotation, record loss, reordering and replay, rejection of an unknown identity at a known address, and three-node exchanges.

## Connecting two Linux devices over BLE

1. Enable the default adapter on each device. Check its public address with `bluetoothctl show`. Each device needs simultaneous LE scanning and advertising, access to the BlueZ system bus, and LE CoC support. Substitute **your own** address and name. Store the database and QR files in a private local directory outside cloud sync.

```sh
umask 077
BIN="$PWD/target/release/daemon"
mkdir -p "$HOME/.local/share/pqbm"
cd "$HOME/.local/share/pqbm"
"$BIN" local.redb init Алиса 02:00:00:00:00:01
"$BIN" local.redb id
"$BIN" local.redb qr my.png
```

Each local command that accesses the database prompts for a password without echoing it. The minimum length is 12 bytes. Choose a long, unique passphrase. There is no password recovery. With redirected stdin, the first line supplies the password. Never pass it as a command-line argument. Running `init` again opens the existing identity. Use a new file to create a different identity.

2. Meet in person, show each other your QR codes, and save the other person’s code as `peer.png`. Use a clear PNG of at most 4096 × 4096 pixels containing a single code with a white border. The scanner reads a file, so take the photo separately. The binary QR code contains a token that masks the handshake. Keep it private and preserve the original bytes. Converting the code to text corrupts them.

```sh
"$BIN" local.redb scan peer.png
"$BIN" local.redb add peer.png "$PEER_FINGERPRINT"
"$BIN" local.redb list
```

Compare the name, `id`, and `fingerprint` with the output of **the `id` command on the other person’s device**. Set `PEER_FINGERPRINT` to the 64 hexadecimal characters after `fingerprint=` on that device. The fingerprint covers the whole card, including the keys and address. The ID is the SHA-256 hash of the signing public key. Repeat the process in the other direction. A file can be copied remotely, so the software alone cannot prove that a meeting took place. The session verifies possession of the private signing keys.

3. Set `PEER_ID` to the value after `id=` in the contact list. After `send`, type a single line of text and press Enter. Start `run` on both devices. Press Ctrl+C to stop it before using any other CLI command with the same database.

```sh
"$BIN" local.redb send "$PEER_ID"
"$BIN" local.redb run
"$BIN" local.redb inbox
"$BIN" local.redb remove "$PEER_ID"
```

To test relaying, add a third node and exchange QR codes between each pair. Queue a message, then start only the sender and relay. Wait for `sync complete`, stop the sender, and start the recipient. Check `inbox` on the relay and recipient. Another encounter should produce no duplicates.

## Wire format and security model

- The `org.example.bluetooth` transport uses a maximum latency of 30,000 ms and the private dynamic PSM `0x0081`. The device with the lower address initiates the connection. [bluer](https://docs.rs/bluer/0.17.4/bluer/l2cap/) provides packet-based L2CAP. The plugin splits records to fit the MTU. Addresses filter connection candidates. The OS may accept a radio connection before the address check, but sync starts only after BTP authentication. While idle, the daemon refreshes its list every eight seconds and checks the contact again before the handshake. Removing a contact does not revoke delivered copies or terminate an active session.
- The QR code contains ML-DSA-44, X25519, and ML-KEM-768 public keys, a name of up to 64 bytes, metadata, and a token. The ordered pair of cards determines the key that masks the first two messages. The initiator signs the context containing the fingerprints and a fresh pair of public keys. The responder signs the same context, the offer, and the reply. HKDF-SHA256 combines both secrets with the exchange hash. SafeTie rejects an all-zero Diffie–Hellman result. Both sides confirm the keys with AEAD before exchanging data.
- Each direction uses a separate key. SafeTie pads application data to a fixed 8,192-byte record, including a 16-byte pseudorandom tag, a random XChaCha20-Poly1305 nonce, and an authenticator. The window looks ahead 64 positions and tracks the last 64 with a bitmask. It advances only after AEAD verification. Tag and fingerprint comparisons use `subtle`. Constant-time behavior across all operations and processors remains unverified.
- Each encounter generates fresh ephemeral keys. During a long session, the sender advances the key chain on the first send after 24 hours of monotonic time. The receiver recognizes the next epoch, accepts delayed records from the previous epoch for up to 30 seconds, and clears expired state on the next read. BTP needs no wall-clock synchronization. The daemon limits encounters to 30 seconds. Handshake sizes, timing, BLE advertisements, and addresses remain observable. There is no proof that traffic is indistinguishable from noise.
- Offline delivery uses a separate hybrid encapsulation to the recipient’s long-term keys. The signature binds the author, text, recipient, expiration time, and KEM response. A relay sees the recipient ID, expiration time, and size and stores an opaque envelope. **Compromising the recipient’s long-term secret allows an attacker to read stored envelopes.** Forward secrecy in the transport session does not protect those envelopes.
- Nodes exchange pages of up to 128 SHA-256 hashes and request missing chunks. After a disconnect, they exchange inventories again. Sync assumes a reliable, ordered channel. BTP itself does not retransmit lost records. Any contact can relay messages. Limits are 256 contacts, 4,096 chunks, and 4,096 bytes of text per message. Messages expire after seven days. The allowed clock lead is five minutes. Accessing the queue removes expired entries, including incoming messages. There are no read receipts.
- redb stores encrypted values and derived indexes. Argon2id derives the key using a random salt. The schema, record count, and sizes remain visible. Encryption cannot prevent deletion, file rollback, or memory inspection of an unlocked process. SafeTie uses `Zeroizing` for primary secrets but cannot guarantee erasure of every temporary copy.

## Post-quantum cryptography and next steps

SafeTie uses the Rust APIs of [fips203](https://docs.rs/fips203/0.4.3/fips203/) and [fips204](https://docs.rs/fips204/) to reconstruct keys from separately derived seeds and select parameters explicitly. [dcrypt](https://docs.rs/dcrypt/latest/dcrypt/) and [rustpq](https://docs.rs/rustpq/latest/rustpq/) offer broader cryptographic toolkits. SafeTie uses a small set of primitives. Its custom hybrid combiner and protocol require independent review. Using PQClean through FFI would add a native cryptography build and an `unsafe` boundary. On Linux, BlueZ uses native D-Bus. A crate’s FIPS name does not imply application certification.

The following work remains before release.

1. Commission an independent audit of the exchange, key separation, and metadata handling. Add test vectors, fuzz decoders, and check for side channels. Forward secrecy for delayed messages requires prearranged single-use keys.
2. Test multiple BlueZ adapters with disconnects, MTU changes, controller limits, and repeated advertising. Only stable public addresses are supported today. Each identity uses one QR token across its contacts.
3. Add per-peer quotas, fair scheduling in both directions, and safeguards against queue exhaustion and message eviction. With a large backlog and a slow BLE connection, the reverse direction may have to wait several encounters.
4. Add hardware-backed key storage, password changes, contact card revocation, Bluetooth privacy addresses, and Wi-Fi Direct as another transport.
