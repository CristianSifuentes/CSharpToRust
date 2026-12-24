<div align="center">

# 🦀 CSharpToRust

**De C# a Rust, concepto por concepto: qué se conserva, qué cambia, qué desaparece y qué aparece.**

<p>
  <img alt="C# 15 / .NET 11" src="https://img.shields.io/badge/C%23-15%20·%20.NET%2011-512BD4?style=for-the-badge&logo=dotnet&logoColor=white">
  <img alt="Rust 1.101" src="https://img.shields.io/badge/Rust-1.101-B7410E?style=for-the-badge&logo=rust&logoColor=white">
  <img alt="Idioma: español" src="https://img.shields.io/badge/idioma-espa%C3%B1ol-235A97?style=for-the-badge">
</p>

[Contexto](CONTEXTO.md) · [El método](#el-método) · [Las cinco preguntas](#las-cinco-preguntas) · [Repo hermano](https://github.com/CristianSifuentes/CSharpToTypeScript)

</div>

---

## Qué es

Un cuaderno de aprendizaje para **interiorizar conceptos de C# y reconstruirlos en Rust**, sin calcar sintaxis. Cada concepto se compara en las dos proyecciones y se anota en qué se parecen, en qué difieren y qué no tiene traducción.

Rust no es "C# sin recolector de basura". No tiene herencia, no tiene `null` ni excepciones, y obliga a hacer explícito quién es dueño de cada dato. Por eso cada traducción **obliga a entender la idea**, no solo a recordar la forma.

> 📖 **Empieza por [CONTEXTO.md](CONTEXTO.md)**. Ahí están los dos maestros del repo: **Alan Kay** (lo que vio en una célula y por qué los mensajes importan más que las clases) y **Kim Jung-gi** (dibujar de memoria: entender la forma en vez de copiar el dibujo).

```text
        C#  ──────────────▶  concepto  ──────────────▶  Rust
   class · interface             ⟨ la forma 3D ⟩            struct · trait
   GC · IDisposable                                          ownership · Drop
   null · excepciones                                        Option · Result
   lock · Task                                               Send/Sync · async
```

## El método

1. **Observar la forma.** Leer el C# original y escribir su *intención* en una frase.
2. **Cerrar la referencia.** Escribir el Rust sin mirar el C#.
3. **Dejar que el compilador revise el volumen.** Cada error de préstamo enseña algo; hay que entenderlo, no solo silenciarlo.
4. **Comparar las proyecciones.** C# y Rust lado a lado, respondiendo las cinco preguntas.
5. **Cambiar la lente.** El mismo concepto en [CSharpToTypeScript](https://github.com/CristianSifuentes/CSharpToTypeScript).

## Las cinco preguntas

| | Pregunta | Ejemplo |
|---|---|---|
| ✅ | **¿Qué se conserva?** | `interface` → `trait` |
| 🔄 | **¿Qué cambia de forma?** | `IDisposable` / `using` → `Drop` |
| ❌ | **¿Qué desaparece?** | herencia de clases, `null`, excepciones, reflexión |
| ✨ | **¿Qué aparece?** | ownership, lifetimes, `Send`/`Sync`, `match` exhaustivo |
| 🧬 | **¿Dónde queda respecto de Kay?** | ¿acerca el código a "células que se envían mensajes"? |

## Requisitos

```bash
rustc --version     # 1.101 o superior (instalado con rustup)
dotnet --version    # 11.0.x, para correr los originales de C#
```

## Fuentes de C#

Los conceptos salen de los repos de C# del autor: `CSharp1` … `CSharp15` (una demo por versión del lenguaje), `CSharpTree`, `OrganismoCSharp`, `SOLID` y los proyectos AutoShop (`Intermediate-programming`, `advanced-programming`).

## Repos relacionados

- [CSharpToTypeScript](https://github.com/CristianSifuentes/CSharpToTypeScript): el mismo ejercicio con otra lente.
- [Rustaceans](https://github.com/CristianSifuentes/Rustaceans): bitácora de Rust, un concepto por commit.
- [RustAdvanced_](https://github.com/CristianSifuentes/RustAdvanced_): Rust avanzado en una sola aplicación.

---

<div align="center">

*El dibujo de memoria no es memoria de dibujos: es comprensión de formas.*

</div>
