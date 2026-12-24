# Deep · Herencia, subtipado y el diamante en Rust

> Complemento de `csharwarroom_/deep.md`. Verificado con rustc 1.101.

## 1 · La teoría: la herencia junta dos cosas distintas

Cook, Hill y Canning, *Inheritance Is Not Subtyping* (1990).

| Pieza | Qué significa | En Rust |
|---|---|---|
| Subtipado | "se puede usar donde se espera X" | `impl Trait for Tipo`, tantos como quieras |
| Herencia de implementación | "recibo el estado y el código de X" | no existe; el estado se compone en un campo |

Rust lleva la tesis del artículo hasta el final y **separa las dos piezas por diseño**:

- **Comportamiento compartido:** los traits, con sus métodos por defecto. No guardan estado.
- **Estado compartido:** un struct dentro de otro (composición), como `DatosObra` dentro de `ObraArteNoAbstracta`.
- La regla de C# es "muchas interfaces, una sola clase base". En Rust queda como "muchos traits, ninguna clase base".

Liskov y Wing, *A Behavioral Notion of Subtyping* (1994): un `impl` promete que el tipo respeta el contrato del trait. El compilador revisa las firmas; el comportamiento lo garantizan tus pruebas (`cargo test`).

## 2 · El problema del diamante

```text
        ObraArte          (trait)
        /      \
   Pintura    Novela      supertraits: ambos definen to_string_obra()
        \      /
         Mixta            trait Mixta: Pintura + Novela
```

| Caso | Qué pasa en Rust |
|---|---|
| Cuántas copias del estado | Ninguna: los traits no tienen campos. El estado vive una sola vez, en el struct. |
| Cuántas veces se implementa la raíz | Una: `impl ObraArte for M` se escribe una sola vez; repetirlo es un error de implementaciones en conflicto. |
| Método de la raíz (`describir`) | Sin ambigüedad: hay un único `impl`, así que `m.describir()` funciona. |
| Mismo método en las dos ramas | `m.to_string_obra()` da el error E0034 (varios candidatos). Rust no elige por ti. |
| Cómo se resuelve | Lo eliges tú en la llamada: `<M as Pintura>::to_string_obra(&m)`. |

Así queda la comparación:

- C++ lo resuelve con herencia `virtual`.
- Python lo resuelve con la linealización C3 (MRO).
- C# lo resuelve con implementación explícita de interfaces.
- Rust no linealiza ni comparte copias: **elimina el estado heredado** y, ante dos métodos con el mismo nombre, **obliga a desambiguar** en el punto de la llamada.

## 3 · En la memoria: cómo es un objeto en Rust

En C# los campos de la base son un **prefijo** de los de la derivada y la vtable también. Una llamada virtual es leer la MethodTable y saltar a un slot fijo.

En Rust un struct **no tiene cabecera**: no hay object header ni MethodTable. Solo están sus campos. La vtable no vive en el objeto, **viaja con el puntero**.

```text
  Pintura { tecnica: u8, datos: DatosObra }    (64 bytes, sin cabecera)
  [ datos: precio | nombre | autor ][ tecnica ][ relleno ]
    offset 0                          offset 56
    └ Rust REORDENÓ los campos: `tecnica` se declaró primero

  &dyn ObraArte  =  fat pointer de 16 bytes
  [ *datos ][ *vtable de (Pintura, ObraArte) ]
                 └─► [ drop | size | align | precio() | ... ]
```

| Concepto | C# (CLR) | Rust |
|---|---|---|
| Cabecera del objeto | object header + MethodTable* | ninguna |
| Campos de la "base" | prefijo garantizado | la base es un campo; Rust elige el orden (`repr(Rust)`) |
| Fijar el orden | `StructLayout` | `#[repr(C)]` |
| Dónde está la vtable | en el objeto (vía MethodTable) | en el puntero (`&dyn` / `Box<dyn>`, 16 bytes) |
| Cuántas vtables | una por clase | una por cada par (tipo, trait) |
| Llamada sin `dyn` | virtual por defecto en interfaces | estática y en línea (genéricos, monomorfización) |
| Convertir a la "base" | gratis, misma dirección | `&p.datos`: en este caso misma dirección, pero no está garantizado |
| `dyn Sub` → `dyn Super` | gratis | *trait upcasting* (estable desde Rust 1.86): cambia el puntero a la vtable |

Verificado con rustc 1.101:

- `size_of::<DatosObra>()` es 56 y `size_of::<Pintura>()` es 64. Esos 8 bytes son el `u8` más el relleno; no hay cabecera.
- `offset_of!(Pintura, datos)` es 0 aunque `datos` se declaró en segundo lugar: el compilador reordena para ahorrar relleno.
- `&Pintura` ocupa 8 bytes; `&dyn ObraArte` y `Box<dyn ObraArte>` ocupan 16.
- `let sup: &dyn ObraArte = sub;` con `sub: &dyn Pictorica` compila (upcasting).

Consecuencias prácticas:

- Sin `dyn` no hay vtable: la llamada se resuelve al compilar y se puede incluir en línea. Pagas el despacho dinámico solo cuando lo pides.
- Como la vtable va en el puntero, un mismo struct puede verse como muchos traits sin que el objeto crezca.
- No hay *thunks* ni ajuste de `this` como en C++: cada par (tipo, trait) tiene su propia vtable con sus slots.
