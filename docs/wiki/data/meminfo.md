# Данные: meminfo и аптайм

> **Статус:** ✅ актуально (этап 3 подтверждён)
> **Обновлено:** 2026-12-01
> **Связанный код:** `src/data/meminfo.rs`, `src/data/mod.rs`

## Назначение

Парсер `/proc/meminfo` — источник всех цифр памяти: сводка usage, шкалы, графики. Плюс аптайм из `/proc/uptime`.

## MemInfo

Все значения в KiB, как их отдаёт ядро:

| Поле | Источник |
|---|---|
| `total` | `MemTotal` |
| `free` | `MemFree` |
| `available` | `MemAvailable` |
| `buffers` | `Buffers` |
| `cached` | `Cached + SReclaimable` |
| `swap_total` / `swap_free` | `SwapTotal` / `SwapFree` |

Расчёты:

- `used = MemTotal − MemAvailable` (насыщение до 0 при отрицательном результате);
- `swap_used = SwapTotal − SwapFree`.

Парсер — чистая функция от текста файла: неизвестные и некорректные строки игнорируются, отсутствующие поля остаются `0`.

## Аптайм

`parse_uptime("12345.67 89012.34") → 12345` — целые секунды.

## Пример

```rust
let info = meminfo::parse(&std::fs::read_to_string("/proc/meminfo")?);
println!("{}", theme::format_size(info.used()));
```

## Тесты

Парсинг полного примера meminfo (включая сложение `Cached + SReclaimable`), некорректные строки, `used()` при отсутствии `MemAvailable`, живой тест против реального `/proc` (`collect_reads_live_proc`).

## Навигация
← [Содержание](../README.md) · [Процессы](processes.md) · [История](history.md)
