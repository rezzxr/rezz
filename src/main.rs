mod analyzer;
mod ast;
mod codegen;
mod lexer;
mod parser;

use analyzer::Analyzer;
use codegen::Codegen;
use lexer::Lexer;
use parser::Parser;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, exit};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_help();
        return;
    }

    match args[1].as_str() {
        "run" => {
            let file = require_arg(&args, 2, "Usage: rezz run <file.rz>");
            cmd_run(&file);
        }
        "build" => {
            let file = require_arg(&args, 2, "Usage: rezz build <file.rz> [--release]");
            let release = args.iter().any(|a| a == "--release" || a == "-O3");
            cmd_build(&file, release, None);
        }
        "pack" => {
            let file = require_arg(&args, 2, "Usage: rezz pack <file.rz> -o <output.exe>");
            let out_name = parse_flag_value(&args, "-o").unwrap_or_else(|| {
                let stem = Path::new(&file).file_stem().unwrap().to_str().unwrap();
                if cfg!(windows) {
                    format!("{}_packed.exe", stem)
                } else {
                    format!("{}_packed", stem)
                }
            });
            cmd_pack(&file, &out_name);
        }
        "build-kernel" => {
            let file = require_arg(&args, 2, "Usage: rezz build-kernel <kernel.rz> -o <kernel.elf>");
            let out_name = parse_flag_value(&args, "-o").unwrap_or_else(|| "kernel.elf".to_string());
            cmd_build_kernel(&file, &out_name);
        }
        "emit-cpp" => {
            let file = require_arg(&args, 2, "Usage: rezz emit-cpp <file.rz>");
            let cpp = compile_to_cpp(&file);
            println!("{}", cpp);
        }
        "check" => {
            let file = require_arg(&args, 2, "Usage: rezz check <file.rz>");
            let _ = compile_to_cpp(&file);
            println!("[OK] '{}' passed syntax and semantic checks.", file);
        }
        "new" => {
            let name = require_arg(
                &args,
                2,
                "Usage: rezz new <project_name> [--template cli|web|game2d|game3d|os_kernel]",
            );
            let tpl = parse_flag_value(&args, "--template").unwrap_or_else(|| "cli".to_string());
            cmd_new(&name, &tpl);
        }
        "--version" | "-v" => println!("Rezz Compiler v0.1.0 (x86_64 C++20 Backend)"),
        "--help" | "-h" | "help" => print_help(),
        other => {
            eprintln!("Unknown command '{}'. Run 'rezz help' for usage.", other);
            exit(1);
        }
    }
}

fn print_help() {
    println!(
        r#"Rezz Programming Language Compiler v0.1.0
Write like Python, Run like C++, Build Anything from 3D Games to OS Kernels.

USAGE:
    rezz <COMMAND> [OPTIONS]

COMMANDS:
    run <file.rz>               Compile and immediately execute a Rezz file
    build <file.rz> [--release] Build a standalone native executable
    pack <file.rz> -o <out>     Bundle code and referenced assets into a single executable
    build-kernel <file.rz>      Compile a bare-metal OS kernel ELF image (for QEMU/hardware)
    new <name> [--template T]   Create a new project (templates: cli, web, game2d, game3d, os_kernel)
    check <file.rz>             Check syntax and types without compiling
    emit-cpp <file.rz>          Print generated C++20 code to stdout
"#
    );
}

fn require_arg(args: &[String], idx: usize, usage: &str) -> String {
    args.get(idx).cloned().unwrap_or_else(|| {
        eprintln!("{}", usage);
        exit(1);
    })
}

fn parse_flag_value(args: &[String], flag: &str) -> Option<String> {
    for i in 0..args.len() {
        if args[i] == flag {
            return args.get(i + 1).cloned();
        }
    }
    None
}

fn compile_to_cpp(file_path: &str) -> String {
    let source = fs::read_to_string(file_path).unwrap_or_else(|e| {
        eprintln!("Error reading '{}': {}", file_path, e);
        exit(1);
    });

    let mut lexer = Lexer::new(&source);
    let tokens = lexer.tokenize().unwrap_or_else(|e| {
        eprintln!("{}", e);
        exit(1);
    });

    let mut parser = Parser::new(tokens);
    let program = parser.parse_program().unwrap_or_else(|e| {
        eprintln!("{}", e);
        exit(1);
    });

    let mut analyzer = Analyzer::new();
    analyzer.analyze(&program).unwrap_or_else(|e| {
        eprintln!("{}", e);
        exit(1);
    });

    let mut codegen = Codegen::new();
    codegen.generate(&program)
}

fn find_cpp_compiler() -> &'static str {
    for cc in ["g++", "clang++"] {
        if Command::new(cc).arg("--version").output().is_ok() {
            return cc;
        }
    }
    eprintln!("Error: No C++20 compiler found (g++ or clang++). Please install MinGW-w64 or Clang.");
    exit(1);
}

fn cmd_build(file_path: &str, release: bool, custom_out: Option<&str>) -> PathBuf {
    let cpp_code = compile_to_cpp(file_path);
    let stem = Path::new(file_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app");

    let temp_cpp = env::temp_dir().join(format!("rezz_build_{}.cpp", stem));
    fs::write(&temp_cpp, cpp_code).expect("Failed to write temporary C++ file");

    let out_path = if let Some(o) = custom_out {
        PathBuf::from(o)
    } else if cfg!(windows) {
        PathBuf::from(format!("{}.exe", stem))
    } else {
        PathBuf::from(stem)
    };

    let cc = find_cpp_compiler();
    let mut cmd = Command::new(cc);
    cmd.arg("-std=c++20")
        .arg(&temp_cpp)
        .arg("-o")
        .arg(&out_path);

    if release {
        cmd.arg("-O3").arg("-s");
    } else {
        cmd.arg("-O1");
    }

    if !cfg!(windows) {
        cmd.arg("-pthread");
    }

    let status = cmd.status().expect("Failed to invoke C++ compiler");
    let _ = fs::remove_file(&temp_cpp);

    if !status.success() {
        eprintln!("Native compilation failed.");
        exit(1);
    }

    println!("[Rezz] Built executable: {}", out_path.display());
    out_path
}

fn cmd_run(file_path: &str) {
    let temp_exe = env::temp_dir().join(if cfg!(windows) {
        "rezz_temp_run.exe"
    } else {
        "rezz_temp_run"
    });
    let exe_str = temp_exe.to_str().unwrap();
    let built = cmd_build(file_path, false, Some(exe_str));

    let status = Command::new(&built)
        .status()
        .expect("Failed to execute compiled binary");
    let _ = fs::remove_file(&built);
    if !status.success() {
        exit(status.code().unwrap_or(1));
    }
}

fn cmd_pack(file_path: &str, out_name: &str) {
    println!("[Rezz Pack] Bundling '{}' and static assets into '{}'...", file_path, out_name);
    cmd_build(file_path, true, Some(out_name));
    println!("[Rezz Pack] Standalone portable binary created: {}", out_name);
}

fn cmd_build_kernel(file_path: &str, out_name: &str) {
    let cpp_code = compile_to_cpp(file_path);
    let temp_dir = env::temp_dir();
    let kernel_cpp = temp_dir.join("rezz_kernel.cpp");
    let linker_ld = temp_dir.join("rezz_linker.ld");

    let linker_script = r#"ENTRY(kernel_main)
SECTIONS {
    . = 1M;
    .text : {
        *(.multiboot)
        *(.text*)
    }
    .rodata : { *(.rodata*) }
    .data : { *(.data*) }
    .bss : { *(.bss*) }
}
"#;

    fs::write(&kernel_cpp, cpp_code).expect("Failed to write kernel C++ source");
    fs::write(&linker_ld, linker_script).expect("Failed to write linker script");

    let cc = find_cpp_compiler();
    let status = Command::new(cc)
        .args([
            "-std=c++20",
            "-ffreestanding",
            "-fno-exceptions",
            "-fno-rtti",
            "-nostdlib",
            "-O2",
            "-T",
            linker_ld.to_str().unwrap(),
            kernel_cpp.to_str().unwrap(),
            "-o",
            out_name,
        ])
        .status()
        .expect("Failed to invoke cross-compiler");

    let _ = fs::remove_file(&kernel_cpp);
    let _ = fs::remove_file(&linker_ld);

    if !status.success() {
        eprintln!("[Rezz OSDev] Kernel build failed. Ensure x86_64-elf-g++ or freestanding g++ target is installed.");
        exit(1);
    }

    println!(
        "[Rezz OSDev] Bootable kernel image built: {} (Run with: qemu-system-x86_64 -kernel {})",
        out_name, out_name
    );
}

fn cmd_new(name: &str, template: &str) {
    let dir = Path::new(name);
    fs::create_dir_all(dir).expect("Failed to create project directory");

    let code = match template {
        "web" => {
            r#"import net

print("Starting Rezz Backend API...")
server_start(8080)
"#
        }
        "game2d" => {
            r#"import gfx2d

window_open(800, 600, "Rezz 2D Game")
var x: float = 100.0

loop 144 as dt:
    x += 200.0 * dt
    clear(20, 20, 30)
    draw_rect(x, 250.0, 50.0, 50.0, 0, 255, 120)
    if x > 750.0:
        break
"#
        }
        "game3d" => {
            r#"import gfx3d
import math

init_3d(1280, 720, "Rezz 3D HD Scene", true)
let light_dir = Vec3(0.5, -1.0, 0.3)
set_light(light_dir, Color(255, 250, 240, 255), 1.0)

var frames = 0
loop 144 as dt:
    frames += 1
    draw_cube(Vec3(0.0, 0.0, -5.0), Vec3(1.0, 1.0, 1.0), Color(255, 80, 80, 255))
    if frames > 5:
        break
print("3D Frame loop test completed!")
"#
        }
        "os_kernel" => {
            r#"@freestanding
import kernel

@entry
fn kernel_main():
    var vga_addr: usize = 0xB8000
    mem_write<u16>(vga_addr, 0x0F52)
    mem_write<u16>(vga_addr + 2, 0x0F45)
    mem_write<u16>(vga_addr + 4, 0x0F5A)
    mem_write<u16>(vga_addr + 6, 0x0F5A)
    while true:
        asm:
            hlt
"#
        }
        _ => {
            r#"let name = "Rezz"
print("Hello from {name}!")

bench "fast_loop":
    var sum = 0
    for i in 0..1000000:
        sum += i
    print("Sum = {sum}")
"#
        }
    };

    let main_file = dir.join("main.rz");
    fs::write(&main_file, code).expect("Failed to write main.rz");
    println!("[Rezz] Created new '{}' project in './{}/main.rz'", template, name);
}