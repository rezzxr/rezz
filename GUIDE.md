# Rezz Language Reference & Guide (`.rz`)

Rezz is a statically typed, ahead-of-time compiled programming language with indentation-based syntax. Source files are transpiled into optimized C++20 and compiled into native executables.

---

## 1. Basic Syntax Rules

- No curly braces `{}` and no semicolons `;`.
- Code blocks (functions, conditionals, loops) open with a colon `:` and are defined by **4-space indentation**.
- Top-level scripting is supported: code executes from line 1 without requiring a `main()` entry point.
- Single-line comments start with `#`.

```python
# Single-line comment
let version = 1
if version == 1:
    print("Boot successful")
```

---

## 2. Variables and Data Types

Variables are declared using two keywords:
- `let` — immutable binding (constant). Reassigning it triggers a compile-time error.
- `var` — mutable variable.

```python
let max_hp = 100        # Immutable
var current_hp = 100    # Mutable
current_hp -= 25        # Now 75
```

### Primitive and Machine Types

Types are inferred automatically, or can be annotated explicitly with a colon:

- `int` — 64-bit signed integer
- `float` — 64-bit floating-point number
- `str` — UTF-8 string literal in double quotes
- `bool` — boolean (`true` or `false`)
- `void` — no return value
- `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`, `usize` — fixed-width integers for systems programming and OSDev
- `ptr<T>` — typed memory pointer

```python
var speed: float = 250.0
var is_alive: bool = true
var vga_addr: usize = 0xB8000
```

---

## 3. Strings and Interpolation

Embed any variable or expression directly inside a string using curly braces `{}`:

```python
let map_name = "Mirage"
var kills = 24
print("Map: {map_name} | Kills: {kills}")
```

### String and Conversion Built-ins

- `to_int(s)` — converts a string to `int`
- `to_float(s)` — converts a string to `float`
- `to_str(val)` — converts a value to `str`
- `split(s, sep)` — splits a string by separator and returns a list
- `contains(s, sub)` — checks if substring exists (`bool`)
- `replace(s, old, new)` — replaces all occurrences of a substring
- `len(container)` — returns the length of a string or list

---

## 4. Collections (Lists and Maps)

### Dynamic Lists

```python
var items = ["AK-47", "AWP"]
items.push("Desert Eagle")      # Append item

let first = items            # Index access
let count = len(items)          # Element count
```

### Maps (Hash Tables)

```python
var config = {"port": "8080", "host": "127.0.0.1"}
let p = config["port"]
```

---

## 5. Control Flow and Loops

### Conditionals (`if`, `elif`, `else`)

```python
var score = 16

if score >= 16:
    print("Victory")
elif score == 15:
    print("Overtime")
else:
    print("Defeat")
```

Logical operators: `and`, `or`, `not`. Comparison operators: `==`, `!=`, `<`, `>`, `<=`, `>=`.

### Loops (`for`, `while`, `loop`)

1. **Range Loop (`for .. in a..b:`):**
   ```python
   # Iterates from 0 to 9 (10 is excluded)
   for i in 0..10:
       print("Tick {i}")
   ```

2. **Collection Loop:**
   ```python
   for weapon in items:
       print(weapon)
   ```

3. **Conditional Loop (`while`):**
   ```python
   var n = 3
   while n > 0:
       print(n)
       n -= 1
   ```

4. **Fixed-Rate Tick / Game Loop (`loop <Hz> as dt:`):**
   Automatically calculates frame delta-time `dt` in seconds and paces execution to the target frequency (or `loop uncapped as dt:` for unlocked frame rates):
   ```python
   var pos_x: float = 0.0
   loop 144 as dt:
       pos_x += 300.0 * dt
       if pos_x > 1000.0:
           break
   ```

Use `break` to exit a loop early and `continue` to skip to the next iteration.

---

## 6. Functions (`fn`) and Structs (`struct`)

### Functions

```python
fn calculate_kd(kills: int, deaths: int) -> float:
    if deaths == 0:
        return to_float(to_str(kills))
    return to_float(to_str(kills)) / to_float(to_str(deaths))

let kd = calculate_kd(20, 10)
print("K/D: {kd}")
```

### Structs and Methods

Structs group fields and methods into custom types. Inside methods, the current instance is accessed via `self`:

```python
struct Player:
    name: str
    hp: int

    fn take_damage(amount: int):
        self.hp -= amount
        if self.hp < 0:
            self.hp = 0

var p = Player()
p.name = "rezzxr"
p.hp = 100
p.take_damage(40)
print("{p.name}: {p.hp} HP")
```

For low-level memory layouts, packed structs without padding are supported via `@packed struct GdtEntry:`.

---

## 7. Language Extensions

### Inline Profiler (`bench`)

Wrap any block in `bench "label":` to measure and print exact execution time in milliseconds:

```python
bench "math_test":
    var acc = 0
    for i in 0..1000000:
        acc += i
```

### Finite State Machines (`state` and `goto`)

Organize complex state transitions cleanly without deeply nested `if/else` chains:

```python
var counter = 0
state Machine:
    Start:
        print("Initializing")
        goto Work
    Work:
        counter += 1
        if counter >= 3:
            goto Done
    Done:
        print("Finished")
        break
```

### Error Handling (`??`, `or return`, `try`/`catch`)

- `??` — returns the fallback value if the left expression is empty or zero:
  ```python
  let port = to_int(env("PORT")) ?? 8080
  ```
- `or return` — cleanly exits on runtime failure:
  ```python
  let content = read_file("config.txt") or return
  ```
- Exception handling:
  ```python
  try:
      let data = read_file("missing.txt")
  catch err:
      print("Read failed: {err}")
  ```

### Concurrency (`spawn`)

Spawns a function call on a detached background thread:

```python
spawn background_worker(100)
```

---

## 8. Standard Library

- **Console & System:** `print(...)`, `input(prompt)`, `sleep(ms)`, `time_now()`, `exec(cmd)`, `env(key)`
- **File I/O:** `read_file(path)`, `write_file(path, text)`, `append_file(path, text)`, `exists(path)`
- **Math:** `rand(min, max)`, `sqrt`, `sin`, `cos`, `tan`, `lerp`, `clamp`
- **Graphics Hooks:** `window_open(w, h, title)`, `clear(r, g, b)`, `draw_rect(...)`, `init_3d(...)`, `draw_cube(...)`
- **Networking Hooks:** `server_start(port)`

---

## 9. Bare-Metal OS Kernel Mode (`@freestanding`)

Adding `@freestanding` at the top of a file disables the OS runtime and heap allocation, allowing direct hardware compilation (`rezz build-kernel kernel.rz -o kernel.elf`):

- `@entry fn kernel_main():` — declares the C-ABI kernel entry symbol (`extern "C"`).
- `mem_read<T>(addr)` / `mem_write<T>(addr, val)` — volatile reads and writes to physical memory addresses.
- `port_in_u8(port)` / `port_out_u8(port, val)` (also `u16`, `u32`) — direct x86 CPU I/O port instructions.
- `asm:` — inline assembly block (`hlt`, `cli`, `sti`).

```python
@freestanding
import kernel

@entry
fn kernel_main():
    var vga: usize = 0xB8000
    mem_write<u16>(vga, 0x0A52)
    while true:
        asm:
            hlt
```

---

## 10. Compiler CLI Reference

- `rezz run file.rz` — compile to a temporary executable and run immediately.
- `rezz build file.rz --release` — build an optimized native binary (`-O3`).
- `rezz pack file.rz -o app.exe` — bundle source into a standalone executable.
- `rezz build-kernel kernel.rz -o kernel.elf` — link a bootable freestanding ELF kernel image.
- `rezz new project_name --template [cli|web|game2d|game3d|os_kernel]` — scaffold a new project from template.
- `rezz check file.rz` — run syntax and semantic checks without emitting a binary.
- `rezz emit-cpp file.rz` — output generated C++20 source code to stdout.
