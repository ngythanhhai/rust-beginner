# Bài 01 — Syntax Tour cho lập trình viên

[English](README.md) | [Tiếng Việt](README_vi.md)

> **Thời gian:** ~2–3 giờ · **Yêu cầu:** [Bài 00](../00-getting-started/README_vi.md) · **Chạy:** `cargo test` trong thư mục này

Bạn đã biết biến, hàm và vòng lặp. Bài này đi nhanh qua cú pháp Rust và dành thời gian cho những chỗ hoạt động khác với điều bạn quen.

## Mục tiêu

Sau bài này bạn có thể:

- giải thích vì sao binding mặc định là bất biến, và khi nào shadowing tốt hơn `mut`
- chọn kiểu số phù hợp và chuyển kiểu một cách tường minh, an toàn
- dùng block, `if` và `loop` như expression tạo ra giá trị
- lặp qua range và array, và thoát khỏi vòng lặp lồng nhau
- nhận ra các lỗi compiler E0384, E0308 và E0317

## Thay đổi tư duy

- **Mặc định là bất biến.** `let x = 5;` giống `const` trong JS hay `final` trong Java. Muốn thay đổi thì phải chủ động khai báo `mut`.
- **Gần như mọi thứ là expression.** Block, `if`, `match` và `loop` đều tạo ra giá trị. Dấu `;` ở cuối biến một expression thành statement và bỏ đi giá trị của nó.
- **Không có chuyển kiểu ngầm.** `i32 + i64` không compile, `if 1 { }` cũng vậy. Bạn phải chuyển kiểu tường minh.
- **Tràn số nguyên là bug, không phải tính năng.** Bản build debug panic khi tràn số. Muốn phép tính quay vòng (wrapping) hay bão hoà (saturating), bạn phải yêu cầu rõ.
- **Kiểu được suy luận bên trong hàm, nhưng chữ ký hàm luôn phải ghi rõ.**

## Khái niệm

### 1. Binding, mutability, shadowing

```rust
let x = 5;           // bất biến
// x = 6;            // error[E0384]: cannot assign twice to immutable variable
let mut y = 5;       // khả biến
y += 1;

let input = "  42 ";
let input = input.trim();                      // shadowing: một binding mới...
let input: i32 = input.parse().expect("NaN");  // ...thậm chí có thể đổi kiểu

const MAX_USERS: u32 = 10_000; // hằng số lúc compile, bắt buộc ghi kiểu
```

`mut` cho phép đổi giá trị của **cùng một** biến. Shadowing tạo một biến **mới** cùng tên, và có thể khác kiểu. Shadowing là cách viết idiomatic khi bạn biến đổi một giá trị qua từng bước (trim, parse, validate), nhờ đó không cần những cái tên như `input_str` và `input_num`. (`.expect()` sẽ được giải thích ở bài 07.)

### 2. Kiểu vô hướng và kiểu phức hợp

| Kiểu | Ví dụ | Ghi chú |
| --- | --- | --- |
| `i8` … `i128`, `isize` | `-5`, `1_000_000` | có dấu; số nguyên mặc định là `i32` |
| `u8` … `u128`, `usize` | `255u8`, `0xff`, `0b1010` | không dấu; `usize` dùng cho index và độ dài |
| `f32`, `f64` | `2.5`, `1e-3` | số thực mặc định là `f64` |
| `bool` | `true`, `false` | |
| `char` | `'a'`, `'é'`, `'🦀'` | một Unicode scalar value 4 byte, không phải 1 byte |
| tuple | `(1, "a", true)` | `t.0`; destructure bằng `let (a, b, c) = t;` |
| array | `[1, 2, 3]`, `[0; 5]` | độ dài cố định, là một phần của kiểu: `[i32; 3]` |

`()` — "unit", tuple rỗng — là giá trị một hàm trả về khi nó không trả về gì, giống `void`.

### 3. Chuyển kiểu tường minh

```rust
let a: i32 = 300;
let b: i64 = i64::from(a);   // không mất dữ liệu, luôn thành công (hoặc: let b: i64 = a.into();)
let c = u8::try_from(a);     // Err(..): 300 không vừa u8 — cách an toàn
let d = a as u8;             // 44: `as` cắt bớt mà không báo gì!
```

Quy tắc chung: `From` / `into()` cho chuyển đổi không mất dữ liệu, `try_from` khi chuyển đổi có thể thất bại, `as` chỉ khi bạn thực sự muốn hành vi cấp thấp. Chạy `cargo run --example numbers` để xem thêm.

### 4. Tràn số nguyên

```rust
let x: u8 = 255;
x.checked_add(1)      // None
x.wrapping_add(1)     // 0
x.saturating_add(1)   // 255
x.overflowing_add(1)  // (0, true)
x + 1                 // build debug: panic! build release: 0
```

So sánh bản debug và bản release:

```bash
cargo run --example numbers
cargo run --release --example numbers
```

### 5. Hàm và expression

```rust
fn area(width: u32, height: u32) -> u32 {
    width * height     // không có `;`: đây là giá trị trả về
}
```

- Kiểu của tham số và giá trị trả về là bắt buộc.
- `return` dùng để thoát sớm; expression cuối cùng là cách trả về idiomatic.

```rust
let y = {
    let a = 3;
    a + 1              // giá trị của block: 4
};
let label = if y > 3 { "big" } else { "small" };  // Rust không có toán tử ba ngôi
```

Chạy `cargo run --example expressions`, sau đó thêm `;` sau `a + 1` và đọc lỗi.

### 6. Điều khiển luồng

```rust
// `loop` + `break` kèm giá trị
let mut n = 0;
let result = loop {
    n += 1;
    if n == 10 {
        break n * 2;
    }
};

for i in 0..3 {}              // 0, 1, 2
for i in (1..=3).rev() {}     // 3, 2, 1
for (i, lang) in ["Rust", "Go"].iter().enumerate() {}

// label cho phép `break` thoát luôn vòng lặp ngoài
'outer: for x in 0..10 {
    for y in 0..10 {
        if x * y == 42 {
            break 'outer;
        }
    }
}
```

- Không có `for (i = 0; i < n; i++)` kiểu C và không có toán tử `++`: viết `i += 1`.
- `while` hoạt động như bạn nghĩ.
- Điều kiện phải là `bool`. Không có truthy/falsy: viết `if !s.is_empty()`, không phải `if s`.

Chạy `cargo run --example loops`.

### 7. In và định dạng chuỗi

```rust
let name = "Ferris";
println!("Hello, {name}!");          // biến viết trực tiếp
println!("{} + {} = {}", 1, 2, 1 + 2);
println!("{:?}", (1, "a"));          // định dạng Debug
println!("{:#?}", [1, 2, 3]);        // Debug dạng đẹp
println!("[{:>8.2}]", 1234.5678);    // [ 1234.57]: rộng 8, 2 chữ số thập phân, căn phải
let s = format!("{name} is {}", 7);  // cùng cú pháp, trả về String
```

`println!` có dấu `!` vì nó là macro (bài 17). Chuỗi định dạng được kiểm tra lúc compile: thiếu đối số là lỗi compile, không phải bất ngờ lúc runtime.

## Nếu bạn đến từ ngôn ngữ khác

| Bạn viết | Trong Rust |
| --- | --- |
| JS `let` / `const` | `let mut` / `let` |
| `cond ? a : b` | `if cond { a } else { b }` |
| `for (let i = 0; i < n; i++)` | `for i in 0..n` |
| `i++` | `i += 1` |
| Python `int` (không giới hạn) | kích thước cố định: `i32`, `i64`, `u64`... |
| Python `-7 // 2` (làm tròn xuống) | `-7 / 2` làm tròn về 0: `-3` |
| Java `(int) x` | `x as i32`, tốt hơn là `i32::try_from(x)` |
| Go `x := 5` | `let x = 5;` |
| `if (str)` truthy | `if !s.is_empty()` |

## Lỗi compiler thường gặp

| Mã | Ý nghĩa | Cách sửa thường gặp |
| --- | --- | --- |
| E0384 | gán hai lần cho binding bất biến | thêm `mut`, hoặc shadow bằng `let` |
| E0308 | lệch kiểu | chuyển kiểu tường minh; tìm dấu `;` thừa |
| E0317 | dùng `if` như giá trị mà thiếu `else` | thêm nhánh `else` |
| E0425 | không tìm thấy giá trị trong scope | kiểm tra chính tả và scope |

`rustc --explain <mã>` in ra giải thích đầy đủ cho mọi mã lỗi.

## Tự kiểm tra

Đoán trước, rồi kiểm chứng bằng cách chạy code trong `sandbox/scratch` (tạo bằng `./scripts/sandbox.sh`).

1. Đoạn này in ra gì?

   ```rust
   let x = 5;
   let x = x + 1;
   {
       let x = x * 2;
       println!("{x}");
   }
   println!("{x}");
   ```

   <details><summary>Đáp án</summary>

   `12`, rồi `6`. `let` bên trong chỉ shadow `x` cho đến hết block.
   </details>

2. Đoạn này có compile không?

   ```rust
   fn double(x: i32) -> i32 {
       x * 2;
   }
   ```

   <details><summary>Đáp án</summary>

   Không: E0308 mismatched types. Dấu `;` biến expression cuối thành statement, nên thân hàm có giá trị `()` thay vì `i32`. Compiler gợi ý xoá dấu chấm phẩy.
   </details>

3. Chuyện gì xảy ra ở đây?

   ```rust
   let x: u8 = 255;
   let y = x + 1;
   ```

   <details><summary>Đáp án</summary>

   Không compile: compiler thấy phép tràn số ngay lúc compile và báo "this arithmetic operation will overflow" (lint `arithmetic_overflow` mặc định là lỗi). Nếu giá trị đến từ input lúc runtime, bản debug sẽ panic còn bản release quay vòng về 0.
   </details>

4. `n` có kiểu gì?

   ```rust
   let n = if true { 1 } else { "one" };
   ```

   <details><summary>Đáp án</summary>

   Không có kiểu nào — đoạn này không compile: E0308, "`if` and `else` have incompatible types". Hai nhánh phải cho ra cùng một kiểu.
   </details>

5. Trong Rust, `-7 / 2` và `-7 % 2` bằng bao nhiêu? Python khác thế nào?

   <details><summary>Đáp án</summary>

   `-3` và `-1`: phép chia số nguyên làm tròn về 0. Trong Python, `-7 // 2` là `-4` và `-7 % 2` là `1` (chia làm tròn xuống).
   </details>

## Bài tập

Mở `src/exercises.rs`, thay từng `todo!()` và chạy test.

| # | Hàm | Luyện |
| --- | --- | --- |
| ex01 | `celsius_to_fahrenheit` | hàm, số thực, trả về bằng expression |
| ex02 | `is_leap_year` | biểu thức boolean |
| ex03 | `fizzbuzz` | `if` như expression, `String` |
| ex04 | `sum_of_squares` | `for` qua range, `mut` |
| ex05 | `collatz_steps` | `while`, shadow một tham số |
| ex06 | `min_max` | array, tuple |
| ex07 | `saturating_add_u8` | kiểu số nguyên, chuyển kiểu, tràn số |

```bash
cargo test          # mọi bài tập
cargo test ex05     # một bài tập
cargo clippy        # khi mọi thứ đã pass
```

Giới hạn mỗi bài khoảng 15 phút trước khi xin gợi ý. Chỉ mở `solutions/` sau khi test của bạn đã pass, rồi so sánh.

## Học cùng AI

**Trước khi làm bài tập**

```text
Tôi là lập trình viên <ngôn ngữ>. 3 khác biệt cú pháp nào của Rust so với <ngôn ngữ>
dễ khiến tôi vấp nhất? Cho mỗi khác biệt một ví dụ 3 dòng.
```

```text
Vì sao Rust mặc định biến là bất biến? Điều đó mang lại gì cho compiler và cho tôi?
```

**Khi bí:** `/hint 01 ex05` — gợi ý nhỏ nhất có ích, không phải đáp án.

**Sau khi test pass:** `/review 01` để được review theo hướng idiomatic, rồi `/quiz 01`.

**Đào sâu hơn**

```text
Cho tôi xem `x as u8`, `u8::try_from(x)` và `x.into()` cho ra gì với x = -1, 255 và 256
(x: i32). Để tôi đoán từng kết quả trước khi bạn tiết lộ.
```

```text
Vì sao Rust panic khi tràn số ở bản debug nhưng lại quay vòng ở bản release?
Đánh đổi ở đây là gì?
```

**Bẫy AI trong bài này:** AI rất hay sửa lỗi lệch kiểu bằng `as`. `as` cắt bớt dữ liệu mà không báo. Hãy hỏi: "phép cast này có thể mất dữ liệu không? `try_from` có tốt hơn không?"

## Checklist

- [ ] Tôi giải thích được khác biệt giữa shadowing và `mut`
- [ ] Tôi giải thích được vì sao `x * 2;` ở dòng cuối của hàm là lỗi
- [ ] Tôi biết khi nào dùng `as`, `into()` và `try_from()`
- [ ] Tôi kể được ba cách xử lý tràn số nguyên một cách tường minh
- [ ] Tôi viết được vòng lặp `loop`, `while`, `for`, và thoát vòng lặp lồng nhau bằng label
- [ ] Mọi test đều pass và `cargo clippy` sạch

## Đọc thêm

- The Rust Book, chương 3 — Common Programming Concepts: https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html
- Rust by Example — Primitives: https://doc.rust-lang.org/rust-by-example/primitives.html
- Rust by Example — Flow of control: https://doc.rust-lang.org/rust-by-example/flow_control.html
- Các method của `u8` (`checked_*`, `wrapping_*`, `saturating_*`): https://doc.rust-lang.org/std/primitive.u8.html
- Cú pháp định dạng `std::fmt`: https://doc.rust-lang.org/std/fmt/

**Bài tiếp theo:** Bài 02 — Ownership (đang lên kế hoạch, xem [chương trình học](../../docs/curriculum_vi.md))
