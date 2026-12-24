# Вычислительная математика

Решения заданий по курсу вычислительной математике НГУ на Rust.

Каждое задание запускается отдельной программой через `cargo run --bin <имя>`.

## Решённые задания

В репозитории реализованы программные решения заданий **1, 2.2, 3, 4, 5, 6, 7 и 8**.

| Задание | Что реализовано | Программа и точка входа | Реализация алгоритмов |
| --- | --- | --- | --- |
| **1. Метод бисекции** | Поиск действительных корней кубического уравнения, определение кратности и подсчёт итераций | `bisect` — [src/bin/bisect.rs](src/bin/bisect.rs) | [src/equations/bisection.rs](src/equations/bisection.rs), [src/equations.rs](src/equations.rs) |
| **2.2. Метод прогонки** | Решение трёхдиагональных СЛАУ, включая варианты с возмущением правой части и переменной главной диагональю | `tridiag` — [src/bin/tridiag.rs](src/bin/tridiag.rs) | [src/tridiagonal.rs](src/tridiagonal.rs); чтение данных — [src/tridiagonal/input.rs](src/tridiagonal/input.rs) |
| **3. Итерационные методы решения СЛАУ** | Методы Якоби и Гаусса—Зейделя, сравнение сходимости по погрешности и невязке | `iter` — [src/bin/iter.rs](src/bin/iter.rs) | [src/slae.rs](src/slae.rs), [src/slae/method.rs](src/slae/method.rs), [src/matrix.rs](src/matrix.rs) |
| **4. Полиномиальные сплайны** | Естественный кубический сплайн на равномерной и неравномерной сетках, сравнение с исходной функцией, GUI и PNG-графики | `spline` — [src/bin/spline.rs](src/bin/spline.rs) | [src/spline.rs](src/spline.rs) |
| **5. Численное интегрирование** | Составные формулы трапеций, Симпсона и Лагранжа на четырёх узлах; сравнение результатов и оценка порядка по правилу Рунге | `integration` — [src/bin/integration.rs](src/bin/integration.rs) | [src/integration.rs](src/integration.rs) |
| **6. Методы решения нелинейного уравнения** | Сравнение бисекции, метода Ньютона, упрощённого метода Ньютона и метода секущих; таблицы итераций | `newton` — [src/bin/newton.rs](src/bin/newton.rs) | [src/equations/iterative.rs](src/equations/iterative.rs), [src/equations/bisection.rs](src/equations/bisection.rs), [src/equations.rs](src/equations.rs) |
| **7. Обыкновенное дифференциальное уравнение** | Задача `y' = y*cos(x)`: метод Эйлера, симметричная схема и компактная схема четвёртого порядка с тремя вариантами старта; погрешности и порядки сходимости | `ode` — [src/bin/ode.rs](src/bin/ode.rs) | [src/ode.rs](src/ode.rs) |
| **8. Уравнение переноса** | Схемы Годунова, Лакса—Фридрихса и неявная центральная схема для трёх начальных профилей; сравнение с точным решением, GUI и экспорт CSV/PNG | `transport` — [src/bin/transport.rs](src/bin/transport.rs) | [src/transport.rs](src/transport.rs); GUI — [src/bin/transport/viewer.rs](src/bin/transport/viewer.rs) |


## Структура проекта

- [src/bin/](src/bin/) — точки входа программ, разбор аргументов, вывод результатов и графические интерфейсы.
- [src/](src/) — библиотечные модули с численными алгоритмами.
- [data/](data/) — примеры входных данных и результаты расчётов.
- [tasks/](tasks/) — условия заданий и PDF-пояснения, в том числе [вывод компактной схемы для задания 7](tasks/Task7_ОДУ_вывод_compact.pdf) и [условие задания 8](tasks/Task8.pdf).
- [tests/](tests/) — тесты сплайнов, ОДУ и уравнения переноса, включая проверки CLI и GUI. Тесты приватных функций находятся в [tests/unit/](tests/unit/).

## Сборка и запуск

Нужны Rust с поддержкой edition 2024 и Cargo. Для окон `spline` и `transport` требуется графическое окружение; режим `--no-gui` позволяет запускать их без открытия окна.

Команды выполняются из каталога с `Cargo.toml`:

```sh
cargo build --release --bins
```

### Задания 1, 3 и 6 — примеры из репозитория

```sh
cargo run --release --bin bisect -- data/bisect/input.csv
cargo run --release --bin iter -- data/slae/slae0.txt
cargo run --release --bin newton -- data/newton/input.csv
```

`iter` выводит результаты в консоль и записывает файл с суффиксом `.res` рядом со входным файлом. Общий разбор CSV для `bisect` и `newton` находится в [src/equations/input.rs](src/equations/input.rs).

### Задание 2.2 — прогонка

```sh
cargo run --release --bin tridiag -- path/to/input.csv
```

`path/to/input.csv` нужно заменить путём к своему файлу. Первая строка — заголовок, остальные содержат значения через `;`: `N; a; c; b; f; ε; γ`. Здесь `a`, `c`, `b` — нижняя, главная и верхняя диагонали; параметры `ε` и `γ` необязательны. Например, файл для системы размерности 3:

```csv
N;a;c;b;f
3;-1;2;-1;2
```

### Задания 4 и 5 — сплайны и интегрирование

```sh
cargo run --release --bin spline -- sin -pi pi 8
cargo run --release --bin integration -- 10
```

Для `spline` доступны функции `sin`, `xsin`, `x2cos`, `xexp`, `abs`. Ключ `--no-gui` отключает окно, `--no-png` — сохранение PNG. Графики сохраняются в `plots/`. Для `integration` аргумент задаёт число элементарных отрезков.

### Задание 7 — ОДУ

```sh
cargo run --release --bin ode -- 0 1 0.1
```

Аргументы: начало и конец отрезка, шаг сетки, необязательный каталог вывода. По умолчанию пять CSV-таблиц записываются в `data/ode/`.

### Задание 8 — уравнение переноса

```sh
# Окно с параметрами по умолчанию
cargo run --release --bin transport

# Расчёт всех трёх профилей без окна
cargo run --release --bin transport -- --no-gui

# Явные h, r, T, каталог вывода и скорость a
cargo run --release --bin transport -- 0.1 0.5 5 data/transport --a 1 --no-gui
```

В GUI можно выбирать профиль и время, менять параметры и применять их кнопкой `Apply parameters`. Запуск окна и изменение параметров не сохраняют файлы: кнопка `Save slice (CSV + PNG)` сохраняет текущий срез выбранного профиля. В режиме `--no-gui` сохраняются все три профиля на заданный момент `T` либо на более ранний момент остановки у границы. Каталог вывода по умолчанию — `data/transport/`.

**Важно:** повторное сохранение перезаписывает одноимённые результаты. Для сохранения предыдущих расчётов используйте отдельные каталоги вывода там, где программа позволяет их указать.

## Проверки

```sh
cargo test --all-targets --no-fail-fast
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```
