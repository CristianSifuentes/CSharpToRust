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

## Mapa mental: C# → Rust

Se amplía con cada tema que se replica. Tema 1: interfaces y clases (`csharwarroom_/Program.cs` → `myproject/src/main.rs`).

```mermaid
mindmap
  root((C# → Rust))
    Interfaces → trait
      Heredar de otra interfaz: sí
      Herencia múltiple: sí
      Métodos por defecto: sí
      Ocultar con new: no
      El hijo reescribe el default del padre: no
    Clases → struct + trait
      Herencia de clases: no, composición
      Clase abstracta: no, trait + struct
      sealed: todo struct lo es
      Constructores: no, función new
      Propiedades: no, métodos
      override ToString: Display
    Memoria
      Stack por defecto
      Heap explícito con Box
      Sin GC, liberación con Drop
    Tipos
      decimal: no existe en std
      NotImplementedException: todo!
```

### Interfaces

| Concepto | C# | Rust |
|---|---|---|
| Declarar | `interface` | `trait` |
| Heredar de otra | `: Base` | `trait Hijo: Base` |
| Heredar de varias | sí | sí, `A + B` |
| Métodos con cuerpo por defecto | sí (C# 8) | sí |
| El hijo reescribe el default del padre | sí | no |
| Ocultar un miembro con `new` | sí | no: ambigüedad, se usa `<T as Trait>::m` |
| Pública que hereda de una privada | error | solo advertencia |
| Herencia cíclica | error | error (E0391) |

### Clases

| Concepto | C# | Rust |
|---|---|---|
| Clase | `class` | `struct` + `impl` |
| Herencia de clases | simple | no existe: composición |
| Clase abstracta | `abstract class` | no existe: `trait` (contrato) + `struct` (estado) |
| Propiedad abstracta `{ get; set; }` | sí | no hay propiedades: dos métodos |
| Inicializar una propiedad abstracta | error CS8050 | no aplica |
| Instanciar algo abstracto | error | un trait no se instancia |
| `sealed` | opcional | todo struct es final |
| `static class` | sí | un módulo |
| `virtual` / `override` | sí | métodos del trait / `dyn Trait` |
| Constructores | sí | no: función asociada `new` o `Default` |
| `override ToString()` | sí | `impl Display` |
| Igualdad | por referencia | por valor (`PartialEq`) |
| `NotImplementedException` | sí | `todo!()` |

### Memoria

| Concepto | C# | Rust |
|---|---|---|
| Dónde vive un objeto | clase en el heap, struct en el stack | stack por defecto, heap con `Box` |
| Quién libera | Garbage Collector | el dueño, al salir de ámbito (`Drop`) |
| Recursos externos | `IDisposable` / `using` | `Drop`, automático |
| `decimal` | sí | no en std: `f64` o el crate `rust_decimal` |
