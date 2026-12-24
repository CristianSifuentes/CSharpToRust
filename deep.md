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

## 4 · En el runtime: por qué las interfaces son otro mecanismo

En C#, una clase implementa N interfaces en cualquier orden. Por eso no existe un número de slot global para `IComparable.CompareTo`, y CoreCLR necesita otro mecanismo: el *Virtual Stub Dispatch*.

En Rust **no hace falta un segundo mecanismo**. La vtable no pertenece al tipo sino al par (tipo, trait), y viaja en el puntero:

```text
  &dyn ObraArte   →  [ *datos ][ *vtable (Pintura, ObraArte) ]   slot fijo
  &dyn Ord        →  [ *datos ][ *vtable (Pintura, Ord) ]        slot fijo
```

| Concepto | C# (CoreCLR) | Rust |
|---|---|---|
| Llamada virtual de clase | MethodTable → slot fijo | no existe (no hay clases) |
| Llamada por interfaz | Virtual Stub Dispatch (búsqueda y caché) | vtable del par → slot fijo, igual de barata |
| Llamada genérica | compartida para referencias, especializada para structs | siempre especializada (monomorfización), sin vtable |

Cada trait tiene su propia vtable, así que el slot de un método siempre es fijo. El costo se paga en espacio: el puntero mide 16 bytes en lugar de 8.

## 5 · C# 8 cambió las reglas: métodos por defecto

| Concepto | C# | Rust |
|---|---|---|
| Interfaz con código | desde C# 8 | desde siempre: métodos con cuerpo en el trait |
| Diamante de métodos por defecto | regla de la "implementación más específica"; si es ambigua, error CS8705 | no puede ocurrir así: un trait hijo no puede reescribir el método del padre |
| Ambigüedad descubierta en ejecución | `AmbiguousImplementationException` | imposible: todo se resuelve al compilar |
| Campos de instancia en la interfaz | no | no: el diamante de estado tampoco puede ocurrir |
| `static abstract` (C# 11) | polimorfismo a nivel de tipo (`INumber<T>`) | funciones y constantes asociadas sin `self` |

Esta es la parte donde C# **se acercó a Rust**. `static abstract` y generic math son, en esencia, traits:

```rust
trait Cero { const CERO: Self; fn uno() -> Self; }
fn suma_uno<T: Cero + Add<Output = T>>() -> T { T::CERO + T::uno() }
// suma_uno::<i32>() → 1   suma_uno::<f64>() → 1   (verificado)
```

En Rust, en cambio, ese polimorfismo de tipo es **el mecanismo principal**, no una extensión.

## 6 · Detalles que suele saber alguien con experiencia

| Detalle | C# | Rust |
|---|---|---|
| Implementación explícita | `void IA.M()` y `void IB.M()` con cuerpos distintos | cada `impl` es independiente: `<X as IA>::m(&x)` → "A", `<X as IB>::m(&x)` → "B" |
| Varianza | `out`/`in`, solo en interfaces y delegados | solo sobre lifetimes: `Vec<&'static str>` → `Vec<&str>` compila |
| `List<Pintura>` → `List<ObraArte>` | no | `Vec<Box<Pintura>>` → `Vec<Box<dyn ObraArte>>`: no (E0308); hay que convertir elemento por elemento |
| struct + interfaz | boxing (salvo con genéricos y llamada *constrained*) | sin boxing: un genérico se especializa, y `&dyn` puede apuntar al stack |
| `sealed` | opt-in; permite devirtualizar | todo struct es final; para un trait se usa el patrón *sealed trait* (supertrait privado) |
| Fragile base class | real: cambiar la base rompe derivadas | no hay herencia de implementación; el riesgo equivalente es agregar un método por defecto que choque con otro (E0034) |
| Retornos covariantes (C# 9) | sí | no: cambiar el retorno es E0053; se usa un tipo asociado (`type Salida`) |

"Favor composition over inheritance" (GoF, 1994) no es una recomendación en Rust: **es la única opción**.

## 7 · Cómo estudiarlo de forma científica: con experimentos

| Hipótesis de C# | Versión en Rust | Cómo medirla |
|---|---|---|
| La llamada virtual es más barata que la de interfaz | `dyn Trait` contra un genérico `T: Trait` | `std::time::Instant` + `std::hint::black_box` en `--release` |
| `sealed` permite devirtualizar | un genérico no tiene vtable que quitar | `rustc -O --emit=asm` y buscar `call` indirectos |
| Un struct se boxea al usarse como interfaz | `&dyn` no reserva heap; `Box<dyn>` sí | contar reservas con un `GlobalAlloc` propio |
| Lo monomórfico es más rápido que lo megamórfico | `Vec<Box<dyn T>>` con 1 tipo contra 8 tipos | `Instant` + `black_box` |
| Los campos de la base son un prefijo | Rust reordena los campos | `size_of`, `offset_of!`, `#[repr(C)]` (sección 3) |

Lecturas propias de Rust:

- *The Rust Reference*: "Trait objects" y "Type layout".
- *The Rustonomicon*: "Subtyping and Variance".
- RFC 3324 (*trait upcasting*).
