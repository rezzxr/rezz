# Rezz

Statically typed programming language compiled to C++20 and native binaries. Written in Rust with zero external dependencies.

[Документация и гайд на русском (GUIDE.md)](GUIDE.md)

## Features

- Indentation-based syntax (4 spaces, no braces or semicolons)
- Built-in tick/game loop (`loop 144 as dt:`) with automatic delta-time calculation
- Inline code profiler (`bench "label":`)
- First-class finite state machines (`state` / `goto`)
- Null-coalescing (`??`) and clean early error exits (`or return`)
- Freestanding bare-metal mode (`@freestanding`) for OS kernels: direct physical memory access (`mem_read`/`mem_write`), CPU I/O ports (`port_in_u8`/`port_out_u8`), and inline assembly (`asm:`)

## Example

```python
let port = to_int(env("PORT")) ?? 8080
print("Listening on {port}")

bench "sum_loop":
    var total = 0
    for i in 0..5000000:
        total += i
    print("Result: {total}")
```

### Freestanding Kernel Example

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

## Quick Start

Download `rezz.exe` from [Releases](https://github.com) or build from source:

```bash
git clone https://github.com
cd rezz
cargo build --release
```

Requires `g++` or `clang++` in your system `PATH`.

```bash
# Run a script
rezz run examples/killer_dx_demo.rz

# Build a standalone binary
rezz build examples/killer_dx_demo.rz --release

# Build a bootable bare-metal ELF kernel
rezz build-kernel examples/mini_os_kernel.rz -o kernel.elf
```

## License

MIT
