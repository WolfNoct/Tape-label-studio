# Этикетки ленточных картриджей HPE, IBM и Dell

Сверка публичных документов от 1 декабря 2026 года. Таблицы предназначены для каталога профилей Windows‑приложения. Указанная поддержка относится к семейству носителя или к явно названной конфигурации. Для выбора конкретного картриджа учитываются модель библиотеки, установленный привод, прошивка и требуемая операция — чтение, запись или чистка.

## Общий формат LTO Ultrium

Обычная оптическая этикетка кодируется USS‑39 (Code 39). Данные состоят из шести символов VOLSER и двух символов Media ID. Для тиража с данными разрешены ASCII `A–Z` и `0–9`. Начальный и конечный знак Code 39 добавляет кодировщик. Декодер должен вернуть, например, `AB0123L9`, а человек должен видеть те же восемь символов. Дополнительный читаемый текст размещается вне штрихкода и его свободных полей. Стандартный восьмисимвольный профиль применяется без контрольного знака. [Спецификация IBM 19P0034 N99211B, с. 3–9](https://www.ibm.com/support/pages/system/files/inline-files/19P0034_N99211B_LTOCARTRIDGELABELSPEC.pdf)

| Поколение или тип | Перезаписываемые | WORM | Нативная ёмкость |
|---|---|---|---|
| LTO‑1 | `L1` | `LR`¹ | 100 ГБ |
| LTO‑2 | `L2` | `LS`¹ | 200 ГБ |
| LTO‑3 | `L3` | `LT` | 400 ГБ |
| LTO‑4 | `L4` | `LU` | 800 ГБ |
| LTO‑5 | `L5` | `LV` | 1,5 ТБ |
| LTO‑6 | `L6` | `LW` | 2,5 ТБ |
| LTO‑7 | `L7` | `LX` | 6 ТБ |
| LTO‑7 Type M | `M8` | — | 9 ТБ |
| LTO‑8 | `L8` | `LY` | 12 ТБ |
| LTO‑9 | `L9` | `LZ` | 18 ТБ |
| LTO‑10 Type A | `LA` | `LH` | 30 ТБ |
| LTO‑10 Type P | `PA` | — | 40 ТБ |

¹ `LR` и `LS` присутствуют в таблице кодов IBM. Поддержка действующих WORM‑носителей с этими кодами конкретной библиотекой не подтверждена, поэтому эти коды сохраняются как справочные. Строки IBM, помеченные как будущее определение или неиспользуемые, в список допустимых типов для печати не входят. [Спецификация IBM, с. 8](https://www.ibm.com/support/pages/system/files/inline-files/19P0034_N99211B_LTOCARTRIDGELABELSPEC.pdf#page=8)

- `M8` относится к LTO‑7 Type M. Для создания Type M в совместимой библиотеке требуется новый неиспользованный перезаписываемый картридж LTO‑7 и подходящий привод LTO‑8. Маркировка предшествует инициализации. У сформированного Type M остаётся `M8`. [Руководство Dell по Type M, с. 20](https://dl.dell.com/manuals/all-products/esuprt_storage_int/esuprt_storage_entry_level_midrange/ml3-tape-library_Compatibility-Matrix_en-us.pdf#page=20)
- Для универсальной чистки подтверждён `CLNU01L1`. IBM задаёт правило `CLNvnnL1`, где `U` означает универсальный картридж, а `v` и `nn` допускают буквы и цифры по формальной спецификации. Для профиля HPE последние две позиции номера числовые. Tri‑Optic также выпускает варианты с `CU`, для которых требуется подтверждение целевого оборудования и ПО. [IBM, с. 7](https://www.ibm.com/support/pages/system/files/inline-files/19P0034_N99211B_LTOCARTRIDGELABELSPEC.pdf#page=7) · [HPE, с. 10](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=10) · [Каталог Tri‑Optic](https://www.tri-optic.com/catalog/default.aspx)
- Для сервисного профиля IBM описывает `DG vnnL1` с одним пробелом ASCII после `DG`. У Tri‑Optic есть отдельные сервисные артикулы с другими кодами поколения. Пробел разрешается только в явно заданном шаблоне сервиса, а служебный префикс выбирается отдельно от обычного тиража. [IBM, с. 7](https://www.ibm.com/support/pages/system/files/inline-files/19P0034_N99211B_LTOCARTRIDGELABELSPEC.pdf#page=7) · [Каталог сервисных артикулов Tri‑Optic](https://www.tri-optic.com/catalog/default.aspx)

## Размеры оптических этикеток

Все размеры в миллиметрах. Заказная раскладка и размеры адресуемой зоны печати относятся к конкретному листу или рулону.

| Параметр | LTO Ultrium, IBM 19P0034 | IBM 3592, IBM 18P8748 |
|---|---:|---:|
| Номинальная длина × высота заготовки | 79 × 17, допуск +0/−0,8 | 88,5 × 11,9, допуск ±0,4 |
| Радиус угла | 1,5 | 1,0, допуск +0,5 |
| Толщина с клеем и возможным RFID, максимум | 0,40 | 0,75 |
| Узкий элемент и межсимвольный интервал | 0,432 +0,030/−0,076 | 0,500 +0,030/−0,070 |
| Широкий элемент, номинал | 1,188 | 1,375 |
| Отношение широкого элемента к узкому | 2,75 | 2,75 |
| Высота штрихов, минимум | 11,1 | 7,0 |
| Свободное поле с каждой стороны, 10 узких модулей | 4,32 | 5,0 |
| Общая длина символа с полями, номинал | 74,088 | 85,75 |

Источники размеров — [IBM 19P0034, с. 3–4](https://www.ibm.com/support/pages/system/files/inline-files/19P0034_N99211B_LTOCARTRIDGELABELSPEC.pdf#page=4) и [IBM 18P8748, с. 3–4](https://www.ibm.com/support/pages/system/files/support/ssg/ssgdocs.nsf/0/85256dd0005311a985256dac00633a2e/%24FILE/18P8748%2CM10321%2CR00%2C001%2CWORDPRO%2CPDF.pdf#page=4).

В обоих профилях штрихи чёрные, фон и свободные поля белые, поверхность матовая, PCS не ниже 0,85 по методу IBM. Для LTO указана минимальная оценка профиля отражения C. Руководства отдельных моделей публикуют собственные допуски. Например, Dell для TL1000/TL2000/TL4000/ML6000 указывает свободные поля 5,25 ±0,25 мм, минимальный модуль 0,254 мм, отношение ширин больше 2,2 и контраст свыше 75%. Эти значения хранятся с соответствующим профилем. Для совместимого LTO‑макета можно выделить по 5,25 мм с каждой стороны и оставить модуль IBM 0,432 мм. При восьми символах данных суммарная длина с такими полями составит 75,948 мм. Это расчётная геометрия для проверки на образце. [IBM, с. 3–4](https://www.ibm.com/support/pages/system/files/inline-files/19P0034_N99211B_LTOCARTRIDGELABELSPEC.pdf#page=4) · [Требования Dell, копия документа производителя](https://www.casa.co.nz/Computers/Storage/Tape/Dell/TL2000/BarcodeMediaLabel_RefernceGuide7_en-us.pdf)

Клеевые этикетки размещаются целиком в углублении на передней стороне картриджа. Ориентация сверяется со схемой конкретного изделия. Например, Dell иллюстрирует горизонтальный текст сверху. Для старого двойного LTO HP ориентация задана меткой стороны ступицы. Образцовые скриншоты и схемы производителя дают расположение элементов, а для масштаба применяются опубликованные размеры. [Dell ML3, пример LTO](https://dl.dell.com/manuals/all-products/esuprt_storage_int/esuprt_storage_entry_level_midrange/ml3-tape-library_Users-Guide_en-us.pdf) · [HPE, с. 5–6](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=5)

## IBM 3592

Обычная строка имеет вид `AB0123JF`, с теми же правилами ASCII для VOLSER и Code 39 без дополнительного контрольного знака. Это отдельная заготовка со своими допусками из таблицы выше. Цвета корпуса и защёлки приведены IBM для распознавания физических носителей. Оформление читаемого текста этикетки задаёт заказчик. [IBM 18P8748, с. 4–7](https://www.ibm.com/support/pages/barcode-label-specification-use-3592-tape-media) · [Актуальная таблица IBM TS4500](https://www.ibm.com/docs/en/ts4500-tape-library/1.12.3?topic=planning-using-3592-tape-drive-media)

| Назначение | Media ID |
|---|---|
| Перезаписываемые, обычные | `JA`, `JB`, `JC`, `JD`, `JE`, `JF` |
| Перезаписываемые, economy | `JJ`, `JK`, `JL`, `JM` |
| WORM | `JR`, `JW`, `JX`, `JY`, `JZ`, `JV` |
| Чистка | `CLNnnnJA`, например `CLN012JA` |
| Сервис по спецификации 18P8748 | `CE nnnJA`, один пробел и три цифры. Для других ревизий сверяется фактический тип носителя. |

`JF` — Advanced Data Type F для TS1170, 50 ТБ нативно. Полный список обозначений объединяет несколько поколений 3592. Справочник совместимости приводов IBM определяет, какие из них можно читать или записывать в конкретной конфигурации. [Коды IBM TS4500](https://www.ibm.com/docs/en/ts4500-tape-library?topic=media-3592-bar-code-label) · [Матрица приводов 3592](https://www.ibm.com/docs/en/3592-rackmount?topic=cartridges-that-are-compatible-3592-tape-drives) · [Руководство IBM 3592 и TS1170](https://www.ibm.com/downloads/documents/us-en/115dcc7d82b6358e)

## Модели библиотек и исключения

### HPE / HP StorageWorks / Compaq

| Модель или семейство | Формат и особенности |
|---|---|
| StoreEver 1/8 G2 и MSL2024 | LTO. HPE отдельно подтверждает поддержку предварительно инициализированного LTO‑9 в соответствующих конфигурациях. [1/8 G2 — маркировка](https://support.hpe.com/hpesc/public/docDisplay?docId=c03596030en_us&docLocale=en_US&page=GUID-D7147C7F-2016-0901-0A7A-0000000008BD.html) · [Условие для LTO‑9](https://support.hpe.com/hpesc/public/docDisplay?docId=sd00003773en_us&page=GUID-B76A6FF3-D1E6-491E-95C9-FD9156BA2699.html) |
| MSL4048, MSL8048, MSL8096 | Общая инструкция LTO для MSL G3. HPE указывает качественные заранее напечатанные этикетки от одобренного поставщика для производственной эксплуатации. Поколение выбирается по комплектации. [Руководство HPE](https://support.hpe.com/hpesc/public/docDisplay?docId=c04006690en_us&docLocale=en_US&page=GUID-D7147C7F-2016-0901-0A7A-000000000865.html) |
| MSL3040, MSL6480 | LTO. Документированы конфигурации LTO‑9. Библиотеки дают настроить длину и выравнивание строки для хоста. MSL6480 также проверяет совместимость по Media ID, если проверка включена. [MSL3040 QuickSpecs](https://www.hpe.com/us/en/collaterals/collateral.a00026511enw.html) · [MSL6480 QuickSpecs](https://www.hpe.com/psnow/doc/c04111416) · [Проверка Media ID](https://support.hpe.com/hpesc/public/docDisplay?docId=c03788698en_us&page=GUID-D7147C7F-2016-0901-035F-0000000004FC.html) |
| ESL G3 | LTO, Code 39, VOLSER длиной 1–13 плюс два символа Media ID в документированном расширенном режиме. В базовом каталоге используется обычный профиль 6+2. Инвентаризация требует читаемую метку. [White paper HPE, с. 13](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=13) |
| ESL E‑Series, ESL 9198/9326 (по комплектации) | LTO, SDLT или DLT. Седьмой символ `L` маршрутизирует LTO, `S` — SDLT. Для очистки LTO здесь также важен `L` на седьмой позиции. EML E‑Series позволяет настраивать выдачу 6–8 символов и их выравнивание. [White paper HPE, с. 14](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=14) · [Опции ESL E‑Series](https://support.hpe.com/hpesc/public/docDisplay?docId=c00096695&docLocale=en_US&page=GUID-A6EAE860-E49F-4AF6-A12D-8655E3FA5554.html) |
| MSL5000/6000, включая серии Compaq | LTO и DLT/SDLT в соответствующих конфигурациях. Тип магазина влияет на маршрутизацию. Библиотека передаёт до восьми символов хосту, есть настройка длины и выравнивания. [White paper HPE, с. 15](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=15) |
| Ранние SureStore 1/9 и 1/20–10/100 | В установках LTO‑1/2 нужен двойной штрихкод HP. Вариант HP LTO‑2 присутствует в каталоге Tri‑Optic как `1700-LD2`. Для реализации отдельного макета нужны размеры, расположение и декодирование обеих полос на подтверждённом экземпляре. DLT‑конфигурации используют профиль своего привода. [White paper HPE, с. 5–6 и 14](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=14) · [Каталог Tri‑Optic](https://www.tri-optic.com/catalog/default.aspx) |
| SureStore 3/30, 6/100, 10/588; 10/180, 20/700; HP 42xx/44xx/72xx/74xx и A4825/A4846 | Архивные DLT‑профили. Для 10/180 и 20/700 HPE описывает `C` для CompacTape III или чистки, `D` для IV, `E` для III XT, `R` для StorageTek 9840 и `L` для LTO. A4825/A4846 требуют `C` для чистки. Некоторые 42xx/44xx/72xx/74xx передают только первые шесть знаков. [White paper HPE, с. 14–15](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=14) |
| Compaq TL891/TL895 и SSL2020 AIT, HP StorageWorks 1/16 | TL891/TL895 имеют настраиваемую выдачу. Для SSL2020 AIT штатные метки имеют контрольный знак. Считыватель 1/16 опционален. У 1/8 G1 и AIT 35 GB автозагрузчика HPE указывает отсутствие считывателя. [White paper HPE, с. 15](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=15) |
| Spectra Cube и T950/T950V из портфеля HPE | HPE публикует конфигурации LTO‑6–10 и WORM. Для фирменного профиля Spectra T950 описаны 6+2 и скрытый контрольный знак после Media ID. Режим раздела для этикеток без контрольного знака настраивается отдельно. Поддержка конкретных вариантов носителя и настройка считывания сверяются по Spectra. [HPE Spectra Cube](https://www.hpe.com/uk/en/collaterals/collateral.a00047732enw.html) · [HPE Spectra T950](https://www.hpe.com/us/en/collaterals/collateral.c05269704.html) · [Руководство Spectra T950](https://support.spectralogic.com/documentation/default-source/user-guides/t950-lumos-user-guide.pdf) |

### IBM

| Модель или семейство | Формат и особенности |
|---|---|
| 3581/3582/3583; TS2900, TS3100, TS3200, TS3310 | LTO соответствующего поколения. В последовательном режиме IBM допускает работу без этикеток у части автозагрузчиков. [Модели и требования IBM](https://www.ibm.com/support/pages/tape-drives-and-bar-code-label-requirements) · [Руководство TS3310](https://www3.software.ibm.com/storage/ts3310/95P3969.pdf) |
| TS3400 | IBM 3592. [Где применяется 18P8748](https://www.ibm.com/support/pages/barcode-label-specification-use-3592-tape-media) |
| TS3500 / 3584 UltraScalable, TS4500 / 3584 | LTO или IBM 3592 по рамам, приводам и логической библиотеке. Для TS4500 подтверждены конфигурации с приводами LTO‑10. [IBM TS3500](https://www.ibm.com/support/pages/system/files/support/ssg/ssgdocs.nsf/0/659ebe03cc916ac185257ad70081b5b6/%24FILE/IBM%20TS3500%20Introduction%20and%20Planning%20Guide.pdf) · [TS4500 — смешанные конфигурации](https://www.ibm.com/docs/en/ts4500-tape-library/1.12.3?topic=drives-mixed-media-in) · [Поддержка LTO‑10 в прошивке TS4500](https://www.ibm.com/support/pages/node/7177266) |
| TS4300, Diamondback, IBM Storage Deep Archive | LTO. IBM публикует этикетки LTO‑10 и условия для подходящих конфигураций TS4300. Для Diamondback подтверждены приводы LTO‑9 и LTO‑10 и отдельная версия ПО Deep Archive. Поддержка носителей Type A, Type P и WORM определяется документацией точной комплектации. [TS4300 — этикетки](https://www.ibm.com/docs/en/ts4300-tape-library?topic=media-bar-code-label) · [TS4300 — прошивки](https://www.ibm.com/support/pages/node/698029) · [Diamondback и Deep Archive](https://www.ibm.com/support/pages/ibm-diamondback-code-update-recommendation) |
| 3494, 3495 и 3490E F1A, исторические 3480/3490/3590 | Исторические полудюймовые заготовки семейства `1687`. У 3494 VOLSER содержит от одной до шести букв или цифр с дополнением пробелами справа, а тип указывается отдельной меткой. Маркеры типа `1` — 3480/3490, `E` — 3490E, `J` — 3590, `K` — удлинённый 3590. Пример сервисного VOLSER — `CE 005`. 3495 документируется с 3490/3490E. Для 3494 с приводами 3592 действует 18P8748. [IBM 3494 GA32‑0448‑02, копия руководства, с. 183–184 PDF](https://ps-2.kev009.com/rs6000/manuals/Tape/3494/3494_Introduction_%26_Planning_Guide_GA32-0448-02.pdf#page=184) · [IBM 3495](https://www.ibm.com/docs/en/zos/2.5.0?topic=management-totalstorage-automated-tape-library-3495-system-attachment) · [IBM 3592](https://www.ibm.com/support/pages/barcode-label-specification-use-3592-tape-media) |
| Magstar MP 3570 с оптическим считывателем, 3575 | Для 3570 IBM описывает семь символов данных на каждой из двух наклеек. Тип стоит первым — `F` для B и чистящего картриджа, `G` для C, `H` для C‑XL. Затем идут шесть позиций VOLSER с пробелами только в конце. Пример `HAB0123`. В режиме Standard Label внешний VOLSER должен совпадать с записанным на ленте. Для 3575 точный макет сверяется отдельно. [IBM Magstar MP 3570, с. 179 PDF](https://www.ibm.com/support/pages/system/files/support/ssg/ssgdocs.nsf/0/6b83c7715d0a347f85256c320045ea07/%24FILE/3570c_og.pdf#page=179) · [Таблица IBM по историческим моделям](https://www.ibm.com/support/pages/tape-drive-model-characteristics-legacy-tape-devices) |

### Dell PowerVault

| Модель или семейство | Формат и особенности |
|---|---|
| TL1000, TL2000, TL4000, ML6000 / ML6010 / ML6020 / ML6030 | LTO. Документация Dell задаёт Code 39 без контрольного знака, стандарт 6+2 и расширенные режимы. По матрице наличие LTO‑8 и Type M зависит от привода и прошивки. Для TL1000 Dell отдельно документирует конфигурации LTO‑9. [Требования Dell, копия документа](https://www.casa.co.nz/Computers/Storage/Tape/Dell/TL2000/BarcodeMediaLabel_RefernceGuide7_en-us.pdf) · [Dell TL2000/TL4000](https://dl.dell.com/manuals/common/powervault_tl2000_tl4000_usersguide3en-us.pdf) · [Dell TL1000 — прошивка с LTO‑9](https://www.dell.com/support/home/en-us/drivers/driversdetails?driverid=71cxr) |
| ML3 и модуль расширения ML3E | LTO. Руководство приводит образец `LTO123L8`. Матрица документирует Type M при нужной прошивке. Dell отдельно подтверждает конфигурации ML3 с LTO‑9. [Dell ML3/ML3E — документация](https://www.dell.com/support/product-details/en-gb/product/ml3-tape-library/resources/manuals) · [Dell — LTO‑9 в ML3 и TL1000](https://www.dell.com/support/kbdoc/en-in/000191878/a-new-piece-of-lto9-media-may-take-longer-than-expected-to-become-ready) |
| 122T, 124T, 128T, 132T, 136T, 160T | Исторические семейства с разными приводами. Подтверждены 122T LTO, 124T LTO и DLT VS160, 128T/132T/136T LTO и SDLT, 160T LTO‑2. Для DLT/VS/SDLT профиль определяется точной комплектацией. [Dell 122T](https://www.dell.com/support/product-details/en-us/product/powervault-lto-122t/resources/manuals) · [Руководство Dell 124T VS160, копия](https://www.manuallib.com/download/2023-11-26/%E6%88%B4%E5%B0%94PowerVault%20124T%20DLT%20VS160%E8%87%AA%E5%8A%A8%E8%A3%85%E8%BD%BD%E6%9C%BA%E7%94%A8%E6%88%B7%E6%8C%87%E5%8D%97.pdf) · [Dell 128T](https://www.dell.com/support/product-details/pt-br/product/powervault-lto-128t/resources/manuals) · [Dell 132T](https://www.dell.com/support/product-details/en-us/product/powervault-lto-132t/resources/manuals) · [Dell 136T](https://www.dell.com/support/kbdoc/en-us/000145038/itdt-se-cli-for-windows-customer-use-of-itdt-to-update-tape-drives-and-run-diagnostics) · [Dell 160T](https://www.dell.com/support/product-details/en-us/product/powervault-lto2-160t/resources/manuals) |

Для TL1000, TL2000, TL4000 и семейства ML6000 Dell описывает режимы выдачи `Standard` и `Standard Six` без Media ID в строке хоста, `Plus Six` с ним, `Extended` с выдачей всех символов, `Media ID Last` и `Media ID First`. При печати стандартной этикетки Media ID остаётся в конце. Например, библиотека может прочитать `AB0123L8`, а передать `AB0123` либо `L8AB0123`. В расширенных режимах считыватель допускает 5–16 символов, Dell рекомендует максимум 12 из‑за физической ширины. Для рабочего шаблона применяются правила конкретной конфигурации. [Документ Dell о маркировке, с. 1–2](https://www.casa.co.nz/Computers/Storage/Tape/Dell/TL2000/BarcodeMediaLabel_RefernceGuide7_en-us.pdf)

## DLT, DLT1, VS и SDLT

Это вкладные этикетки без клея. Заготовка вставляется в паз картриджа. Во многих старых устройствах длина и седьмой символ зависят от того, как библиотека интерпретирует метку. В приведённых HPE профилях используется Code 39 без контрольного знака. [White paper HPE, с. 5 и 11–12](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=11) · [Quantum, схема установки и требования](https://qsupport.quantum.com/freedownloads/m1500/642100907A01.pdf#page=76)

| Носитель | Правило из отраслевой документации |
|---|---|
| DLT CompacTape III/III XT/IV | Шесть символов VOLSER. Если библиотека требует седьмой, встречаются `D`, `E` и `C`. Трактовка `E` различалась у поставщиков. Для конкретных SureStore действует карта из таблицы HPE. |
| DLT1 / VS80 на носителе Type IV | Типовой профиль HPE `[A-Z]{2}[0-9]{4}B`. Для зарезервированных `CLN` и `DG ` действуют сервисные правила. |
| DLT VS160 | DLTtape VS1 с собственным чистящим картриджем. Dell 124T VS160 требует ANSI/AIM BC1‑1995 Code 39. Для полного профиля требуется уточнить размер вкладыша и точное содержимое реальной метки. [Руководство Dell 124T VS160, раздел установки, копия](https://www.manualslib.com/manual/2831817/Dell-Powervault-124t-Dlt-Vs160.html) |
| SDLT 220/320 и SDLT 600 | Допускаются варианты 6+`S` по HPE и 6+`S1`/`S2`/`S3` в профилях, описанных для Quantum. Суффикс и поддерживаемая длина берутся из конкретного профиля. Выбор SDLT для старого Dell требует проверки модели и привода. |

Источники правил — [HPE, с. 11–12](https://www.tri-optic.com/media/pdf/WP_barcode.pdf#page=11) и [Dell PowerVault DLT, VS and SDLT Media Handbook](https://dl.dell.com/manuals/all-products/esuprt_ser_stor_net/esuprt_powervault/powervault-lto-132t_reference%20guide_en-us.pdf).

## Цвета, шаблоны и бланки Tri‑Optic

Для оптического кода определяющими остаются геометрия и контраст чёрных штрихов и белых промежутков. Цвет читаемой зоны может задаваться заказчиком. Хранить цветовые схемы можно независимо от профиля библиотеки и кода носителя. Исторический каталог Tri‑Optic показывает три палитры цифр. Названия ниже описывают визуальные образцы, без цветовых координат и допусков для печати. Для букв Tri‑Optic предлагает указывать фон вручную. Предустановленная схема зависит от артикула. [IBM LTO, с. 5](https://www.ibm.com/support/pages/system/files/inline-files/19P0034_N99211B_LTOCARTRIDGELABELSPEC.pdf#page=5) · [Палитры Tri‑Optic, с. 2](https://www.tri-optic.com/media/pdf/TriOpticInformationLetter.pdf#page=2)

| Цифра | Standard | Vibrant | Pastel |
|---|---|---|---|
| 0 | красный | красный | персиковый |
| 1 | коричневый | жёлтый | жёлтый |
| 2 | зелёный | зелёный | светлый оливково‑зелёный |
| 3 | тёмно‑синий | голубой | светло‑голубой |
| 4 | серый | серый | светлый золотистый |
| 5 | оранжевый | оранжевый | светлый жёлто‑зелёный |
| 6 | голубой | розовый | оранжевый |
| 7 | тёмно‑зелёный | тёмно‑зелёный | светло‑зелёный |
| 8 | бежевый | жёлто‑оранжевый | светло‑розовый |
| 9 | фиолетовый | фиолетовый | лавандовый |

- Подтверждены варианты HZ и VT, WORM, чистящие, диагностические, и особые версии AB, Q и SL. Буквы HZ/VT относятся к оформлению этикетки. AB может определять направление чтения. В каталоге Q и SL встречаются как версии с контрольным знаком. Справка Tri‑Optic указывает, что этот знак добавляется в штрихкод и отсутствует в видимом VOLSER. Точный алгоритм и порядок данных каждого Q/SL проверяются отдельно. Для базовых LTO, 3592 и Dell профилей действует соответствующий восьмисимвольный формат. [Каталог Tri‑Optic](https://www.tri-optic.com/catalog/default.aspx) · [FAQ Tri‑Optic](https://www.tri-optic.com/media/pdf/TriOpticFrequentlyAskedQuestions.pdf)
- Из упаковок выводится вместимость одного листа. `TTG-LTO-FACESTOCK` для LTO и ряда совместимых заготовок — 20, `TTG-DLT-CARDSTOCK` для DLT/SDLT — 28, `TTG-1687-FACESTOCK` для исторических полудюймовых носителей — 40, `TTG-3592-FACESTOCK` — 20. Размер бумаги, координаты позиций, шаг, порядок печати и допуски проверяются по физическому листу или PDF со шкалой 1:1. [Каталог бланков Tri‑Optic To Go, с. 4–6 и 13–17](https://www.tri-optic.com/media/pdf/TTG-BROCH_Web.pdf#page=4)
- Публичные карточки содержат, например, `1700-009` для LTO‑9, `1700-9LZ` для LTO‑9 WORM, `1700-00A` для LTO‑10 Type A, `1700-APA` для Type P и `1700-ALH` для WORM. Суффиксы и префиксы в артикуле Tri‑Optic хранятся отдельно от двухсимвольного Media ID. В портале есть [другие артикулы и настройки](part-finder.md), включая Vibrant‑Phaser. [Открытый каталог Tri‑Optic](https://www.tri-optic.com/catalog/default.aspx)
- Точные RGB/CMYK/ICC или измеренные цвета отпечатка для Vibrant‑Phaser и TruMatch не подтверждены. Ссылка `Color Tables` на публичной странице поддержки не отдала файл при проверке. Для цифрового совпадения нужен исходный векторный образец или таблица значений. Для совпадения отпечатков нужна эталонная карта для конкретного принтера, тонера и материала. [Документы поддержки Tri‑Optic](https://www.tri-optic.com/support.aspx) · [Наблюдения из FAQ портала](faq-notes.md)

## Правила реализации и приёмки

1. Разделить профиль картриджа, оптический формат, цветовой шаблон, бланк и параметры выдачи хосту. Каталог может хранить точные артикулы на одном физическом формате. Это позволит выпускать разные макеты с одинаковыми данными и проверять совместимость по модели и приводу.
2. Валидировать VOLSER отдельно от Media ID. Генерировать последовательность только по полю VOLSER, сохранять ведущие нули и не изменять зарезервированные признаки назначения. Пример трёх последовательных носителей — `AB0099L9`, `AB0100L9`, `AB0101L9`. Tri‑Optic подтверждает включительные числовые диапазоны и кратность тиража. Порядок переноса через буквенные позиции, Locked Positions и порядок дубликатов портала требуют контрольных примеров. [Руководство Tri‑Optic, с. 1](https://www.tri-optic.com/media/pdf/TriOpticInformationLetter.pdf#page=1) · [История портала](queue-controls.md)
3. Независимым Code 39 декодером проверить экспорт и тестовый отпечаток. Минимальный набор строк — `AB0123L9`, `AB0123LZ`, `AB0123M8`, `AB0123LA`, `AB0123PA`, `AB0123LH`, `CLNU01L1`, `DG A01L1`, `AB0123JF`, `AB0123JV`, `CLN012JA`, `CE 012JA`. Обычный профиль должен отклонять введённый пробел и тип носителя из другого семейства. Диагностический профиль сохраняет ровно один заданный пробел ASCII.
4. Печатать пробный лист в масштабе 100% и мерить физические границы, положение, свободные зоны и высоту штриха. Проверять читаемость оригинального отпечатка и отображаемое имя картриджа при инвентаризации в целевой библиотеке. Для повторной печати сохраняется версия шаблона и бланка, использованная в тираже.
5. Если применяется RFID, кодирование метки и оптическая печать проходят отдельные проверки. IBM требует совпадения VOLSER и Media ID в оптической и RFID‑частях и определяет структуру полей, блокировку записи и требования к носителю. [IBM LTO, с. 5–8](https://www.ibm.com/support/pages/system/files/inline-files/19P0034_N99211B_LTOCARTRIDGELABELSPEC.pdf#page=6) · [IBM 3592, с. 5–7](https://www.ibm.com/support/pages/barcode-label-specification-use-3592-tape-media)

## Оставшиеся данные для полного каталога

| Что нужно подтвердить | Чего достаточно для проверки |
|---|---|
| Применимость LTO‑10 у HPE StoreEver и Dell PowerVault, конкретная поддержка Type P/WORM у конфигураций IBM и Spectra | Официальная таблица текущей версии конкретной модели с номером привода или запись конфигурации и прошивки с матрицей носителей. Конфигурации HPE Spectra Cube/T950 с LTO‑10 подтверждены отдельно. |
| Архивные варианты IBM 3480/3490/3590, 3570/3575, HPE/Compaq AIT и 9840, DLT VS и SDLT | Датированный чертёж артикула с допусками или физический образец, исходный скан с линейкой и результат декодирования. Должны быть указаны модель, привод и назначение этикетки. |
| Двойной LTO‑1/2 у HP, точные Q/SL/AB, нестандартные сервисные коды | По одному подтверждённому макету и результату декодирования каждого используемого артикула, включая контрольный знак и служебные пробелы. |
| Фирменные палитры и листы | Цветовые таблицы или контрольные PDF Tri‑Optic, образец каждого реального бланка, контрольная печать на целевой очереди. |
| Полная выдача Part Finder по аккаунту | Список доступных моделей и артикулов или читаемые выгрузки подбора. Публичный каталог подтверждает варианты носителей и артикула, а выбор конкретного аккаунта зависит от его доступных заготовок. |

