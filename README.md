# CSharpToRust · Guía rápida

> Lo esencial para crear, compilar, probar y ejecutar un proyecto de Rust con Cargo.

## En 10 segundos

```bash
cargo new mi_proyecto && cd mi_proyecto
cargo run
```

## 1 · Verificar la instalación

```bash
rustc --version   # el compilador
cargo --version   # el gestor de proyectos y paquetes
```

## 2 · Crear un proyecto

| Quiero… | Comando |
|---|---|
| un **ejecutable** (tiene `main`) | `cargo new mi_proyecto` |
| una **librería** (código reutilizable) | `cargo new --lib mi_libreria` |

```bash
cargo new mi_proyecto
cd mi_proyecto
```

Estructura que se genera:

```text
mi_proyecto/
├── Cargo.toml      ← nombre, versión y dependencias (como el .csproj)
└── src/
    └── main.rs     ← punto de entrada (lib.rs si es librería)
```

## 3 · Compilar, probar y ejecutar

| Acción | Comando | Equivalente en .NET |
|---|---|---|
| Compilar **y** correr | `cargo run` | `dotnet run` |
| Solo compilar | `cargo build` | `dotnet build` |
| Compilar optimizado | `cargo build --release` | `dotnet build -c Release` |
| Correr pruebas | `cargo test` | `dotnet test` |

> Lo compilado queda en `target/` (`target/debug` o `target/release`) y está ignorado en `.gitignore`.
