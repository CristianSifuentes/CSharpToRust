# 細胞 · Lo que Alan Kay vio en una célula — de C# a Rust

> Documento de contexto del repo **CSharpToRust**. Tiene dos maestros: **Alan Kay** (qué es un objeto) y **Kim Jung-gi** (cómo se internaliza una forma). Antes de traducir una sola línea de C# a Rust, fijamos la idea que da origen a los objetos.
> En este repo cada concepto se traslada con la misma pregunta: **¿qué se conserva, qué cambia y qué deja de existir?**

---

## 1. La idea original

Alan Kay estudió **matemáticas y biología molecular** en la Universidad de Colorado (licenciatura de 1966) antes de llegar a la computación. En Utah y luego en Xerox PARC diseñó **Smalltalk** y acuñó el término *programación orientada a objetos*. Su modelo mental no era una máquina de engranajes, sino un **tejido vivo**:

| Biología | Software según Kay | Qué protege |
|---|---|---|
| **Célula**: unidad autónoma con su propio metabolismo | **Objeto**: estado y proceso propios | la autonomía |
| **Membrana** semipermeable con **receptores** | **Encapsulación** con una interfaz de mensajes | el interior |
| **Señales químicas** que un receptor interpreta | **Paso de mensajes**: el receptor decide qué hacer | el acoplamiento débil |
| Billones de células **sin CPU central** | **Descentralización** | la escala |
| Un tejido sobrevive a la muerte de células sueltas | **Tolerancia a fallos parciales** | la resiliencia |
| La célula decide *en el momento* cómo responder | **Enlace tardío** (*late binding*) | la evolución del sistema |

> Precisión biológica: la membrana no es *impermeable*, es **selectivamente permeable**. Deja pasar solo lo que tiene un canal o un receptor que lo reconozca. Esa es justamente la metáfora correcta de una interfaz: no un muro, sino una **aduana**.

Kay resumió más tarde que la gran idea no eran los objetos, sino los **mensajes**. Para él, la POO se reduce a tres cosas: mensajería, retención y protección local del estado, y enlace tardío extremo de todo. La herencia y las jerarquías de clases, que dominaron C++, Java y C#, **no figuran en esa definición**.

### Su herencia hoy
- **Microservicios**: cada servicio con su propia base de datos, comunicado solo por la red.
- **Modelo de actores**: Erlang/OTP ("*let it crash*"), Akka, y en .NET **Orleans** (actores virtuales) y Akka.NET.
- **Internet**: nodos autónomos y enrutamiento que tolera fallos. Kay la ponía como ejemplo de un sistema que nunca se ha detenido.

---

## 2. Por qué esta idea es el mejor punto de partida para C# → Rust

C# hereda la tradición **Simula → C++ → Java**: clases, herencia, `virtual`/`override`. Rust **rompe deliberadamente** con esa tradición: **no tiene herencia de implementación**. Paradójicamente, eso lo acerca más a la biología de Kay en unos ejes y lo aleja en otros.

| Eje de Kay | C# | Rust | ¿Más cerca de Kay? |
|---|---|---|---|
| **Célula** (estado + comportamiento) | `class` con campos y métodos | `struct` (datos) + `impl` (comportamiento), separados | ≈ |
| **Membrana** | `private`/`protected`/`internal` por miembro | privacidad por **módulo**: todo es privado salvo `pub` | ≈ |
| **Nadie toca el interior ajeno** | Convención: una referencia compartida permite mutar desde cualquier lado | **Ownership + borrow checker**: o un dueño muta (`&mut`) o muchos leen (`&`), nunca ambos | **Rust** ✦ |
| **Receptores** (lo que la célula entiende) | `interface` | `trait` (sin estado, con implementaciones por defecto) | ≈ |
| **Herencia** | `class Neurona : Celula` | ❌ no existe; composición + traits | **Rust** (Kay no la exigía) |
| **Mensajes** | llamada a método; `System.Threading.Channels`; Orleans | llamada a método; **canales** `std::sync::mpsc`, `tokio::sync::mpsc`; actores como tareas que poseen su estado | ≈ |
| **Protocolo de mensajes cerrado** | jerarquías cerradas y uniones (C# 15) | `enum` + `match` **exhaustivo** | **Rust** ✦ |
| **Enlace tardío** | `virtual`, `dynamic`, reflexión | `dyn Trait` (vtable); genéricos **monomorfizados** (enlace temprano por defecto) | **C#** ✦ |
| **Concurrencia segura entre células** | `lock`, `Interlocked`; las carreras de datos se detectan en ejecución (si se detectan) | `Send`/`Sync`: las carreras de datos **no compilan** | **Rust** ✦ |
| **Muere una célula, vive el tejido** | excepción no capturada en un hilo → el proceso cae | `panic!` en un hilo → `join()` devuelve `Err`, los demás siguen | **Rust** ✦ |
| **Metabolismo y fin de vida** | GC no determinista + `IDisposable`/`using` | `Drop` **determinista** al salir del ámbito (RAII) | **Rust** ✦ |
| **"No entiendo este mensaje"** | `DynamicObject.TryInvokeMember` | ❌ no hay equivalente: el compilador rechaza el mensaje | **C#** ✦ |

**Lectura:** Rust convierte en **leyes del compilador** varias ideas que en Kay eran principios de diseño: aislamiento del estado, nadie muta el interior ajeno y fallos contenidos. A cambio, renuncia al **enlace tardío extremo**, la parte más "smalltalkiana" de su visión. C# está en el medio: tiene más dinamismo que Rust y menos garantías.

---

## 3. La misma célula, dos membranas

**C#**: la membrana es el modificador de acceso, y la herencia permite especializar.

```csharp
public sealed record Senal(double Costo);

public abstract class Celula(string nombre)
{
    private double _atp = 100;                       // interior: nadie lo toca
    public string Nombre { get; } = nombre;
    public double Atp => _atp;                       // receptor de solo lectura
    public void Recibir(Senal s) => _atp -= s.Costo; // el mensaje entra por la membrana
    public abstract string CumplirFuncion();         // cada tipo de célula responde distinto
}

public sealed class Neurona(string nombre) : Celula(nombre)
{
    public override string CumplirFuncion() => "transmitir impulsos";
}
```

**Rust**: los datos, el comportamiento y la especialización viven por separado. No hay clase base, sino un **trait compartido**.

```rust
pub mod celula {
    pub struct Senal { pub costo: f64 }

    pub struct Neurona {
        nombre: String, // privado fuera del módulo `celula`: la membrana
        atp: f64,
    }

    impl Neurona {
        pub fn new(nombre: &str) -> Self { Self { nombre: nombre.into(), atp: 100.0 } }
        pub fn atp(&self) -> f64 { self.atp }                       // receptor de solo lectura
        pub fn recibir(&mut self, s: Senal) { self.atp -= s.costo } // exige acceso exclusivo
    }

    pub trait Funcion { fn cumplir_funcion(&self) -> &'static str; }
    impl Funcion for Neurona { fn cumplir_funcion(&self) -> &'static str { "transmitir impulsos" } }
}
```

| Qué observar | C# | Rust |
|---|---|---|
| Quién puede mutar el ATP | cualquiera que tenga la referencia y llame a `Recibir` | solo quien tenga `&mut Neurona` **en exclusiva** en ese momento |
| Dónde vive la frontera | en la clase | en el **módulo** |
| "Ser una célula" | heredar de `Celula` | implementar el trait `Funcion` |
| Fin de vida | cuando el GC decida | al salir del ámbito (`Drop`) |

---

## 4. Mensajes de verdad: células que no comparten memoria

En C# el mensaje suele ser una llamada a método directa. El estilo de Kay, con un buzón y un proceso aislado, se puede expresar así:

| | C# | Rust |
|---|---|---|
| Buzón | `Channel<Senal>` | `mpsc::channel::<Senal>()` |
| Célula viva | `Task` que lee el canal | hilo o tarea que **posee** su estado y lee el canal |
| Protocolo | `abstract record Senal` + `switch` | `enum Senal` + `match` exhaustivo |
| Garantía de aislamiento | disciplina del programador | **el estado se mueve dentro del hilo** (`move`): fuera de él ya no existe |
| Actor distribuido | **Orleans** (Microsoft), Akka.NET | crates como `actix`, o `tokio` + canales; en el ecosistema, `ractor` |

```rust
use std::{sync::mpsc, thread};

enum Senal { Glucosa(f64), Apoptosis }

fn main() {
    let (tx, rx) = mpsc::channel();
    let celula = thread::spawn(move || {          // el estado vive SOLO dentro de esta célula
        let mut atp = 0.0;
        for senal in rx {
            match senal {                          // si se agrega una variante, esto no compila hasta cubrirla
                Senal::Glucosa(g) => atp += g * 30.0,
                Senal::Apoptosis => break,
            }
        }
        atp
    });
    tx.send(Senal::Glucosa(1.0)).unwrap();
    tx.send(Senal::Apoptosis).unwrap();
    println!("ATP final: {}", celula.join().unwrap()); // ATP final: 30
}
```

---

## 5. Dónde se rompe la metáfora, en cada lenguaje

- **C#**: la herencia profunda reintroduce el "reloj de engranajes". Un cambio en `Celula` se propaga a todas las hijas: es el *problema de la clase base frágil*. Kay criticó justamente esta deriva.
- **Rust**: sin enlace tardío extremo no existe `doesNotUnderstand:`. Las células no pueden "aprender" mensajes nuevos en ejecución. El organismo está **fijado en compilación**, y esa es su fortaleza y su límite.
- **Ambos**: dentro de un proceso, los "mensajes" siguen siendo llamadas síncronas a menos que se elijan canales o actores. La biología de Kay es una **decisión de arquitectura**, no algo que el lenguaje regale.

---

## 6. Preguntas guía para cada traducción en este repo

Cada concepto de C# que se replique aquí debería responder:

1. **¿Qué se conserva?** La idea viaja intacta (por ejemplo, `interface` → `trait`).
2. **¿Qué cambia de forma?** Misma intención, otro mecanismo (por ejemplo, `IDisposable` → `Drop`).
3. **¿Qué desaparece?** No existe en Rust y hay que rediseñar (herencia, `null`, excepciones, reflexión).
4. **¿Qué aparece?** Rust lo exige o lo ofrece y C# no (ownership, lifetimes, `Send`/`Sync`, `match` exhaustivo).
5. **¿Dónde queda respecto de Kay?** ¿La traducción acerca o aleja el código de "células que se envían mensajes"?

---

## 7. Material relacionado

**Local**, en `~/Documents/workspace/NET`:
- `OrganismoCSharp`: la célula eucariota en C# 15, con 71 reglas verificadas.
- `EukaryoticCell`
- `lo-que-alan-kay-vio-en-una-celula`: las láminas de membrana, mensajes, enlace tardío, organismo y biosfera.

**En Rust**: `../Rustaceans`, en especial interior mutability, `Drop`, `Send`/`Sync` y atomics.

**Para profundizar:**
- Alan Kay, *The Early History of Smalltalk* (1993).
- La correspondencia de Kay sobre el significado de la POO (2003).
- Joe Armstrong, tesis *Making reliable distributed systems in the presence of software errors* (2003).
- *The Rust Programming Language*, capítulos 16 (concurrencia) y 18 (POO en Rust).

---

# 筆 · El otro maestro: Kim Jung-gi y el dibujo de memoria

> Kay enseña **qué** mirar: la célula y el mensaje. Kim Jung-gi enseña **cómo** aprender a dibujarlo en cualquier perspectiva sin calcar.

**Kim Jung-gi** (Corea del Sur, 1975–2022) fue ilustrador y dibujante de cómic y manhwa. Entre sus obras están *TLT — Tiger the Long Tail* y el dibujo de *SpyGames*, con guion de Jean-David Morvan. Trabajaba en tinta directa con pincel recargable, estilógrafo o bolígrafo, **sin boceto previo y sin referencias**. Resolvía escenas corales con decenas de personajes, vehículos y arquitectura en perspectivas extremas, incluido el ojo de pez. Saltaba de una zona del papel a otra sin orden aparente y el conjunto mantenía peso, volumen y rotación coherentes. Se le compara a menudo con Katsuhiro Otomo, Katsuya Terada y Moebius.

Su secreto no era la mano, sino la **biblioteca interior**: había estudiado tantas formas en tres dimensiones que podía rotarlas mentalmente y proyectarlas en cualquier ángulo. **No copiaba dibujos: reconstruía volúmenes.**

## La analogía para este repo

| Kim Jung-gi | Aprender Rust desde C# |
|---|---|
| La **forma 3D** de una mano, un auto o un edificio | El **concepto**: encapsulación, polimorfismo, ciclo de vida, concurrencia |
| La **proyección** en una perspectiva concreta | La **sintaxis** de un lenguaje concreto: C#, Rust o TypeScript |
| **Ojo de pez, multipunto de fuga**: la misma escena deformada por otra lente | La misma idea vista por otro sistema de tipos: ownership deforma la "lente" de C# |
| **Calcar** una referencia | Traducir línea a línea de C# a Rust. Produce "C# con sintaxis de Rust", que no es idiomático |
| **Dibujar de memoria** | Cerrar el archivo de C# y escribir Rust desde el **entendimiento** de la forma |
| **Caos controlado**: saltar por el papel y conservar volumen y rotación | Saltar entre conceptos sin orden lineal y conservar los **invariantes**: tipos, ownership y lifetimes |
| La **tinta no se borra** | En Rust, el compilador no deja pasar un trazo incoherente. Cada error de préstamo es una línea de volumen mal rotada |
| **Versatilidad de estilos** (manhwa, cartoon, tradicional, figura libre) | Cada lenguaje tiene su **idioma propio**: el Rust idiomático no es C# reescrito |
| **Estudio anatómico** (sus cuadernos de figura) | Estudiar los "huesos" de Rust: memoria, `Drop`, `Send`/`Sync`, vtables, monomorfización |

## Kay + Kim: un mismo método

- Kay miró una célula y vio un **objeto**. Kim miró un cuerpo y vio **volúmenes que rotan**. Los dos buscaron la estructura bajo la superficie.
- Una vez internalizada la estructura, la superficie es libre: Kay pudo concebir Smalltalk, Internet y los actores; Kim pudo dibujar cualquier escena desde cualquier ángulo.
- **El objetivo de este repo no es tener ejemplos de Rust, sino una biblioteca interior.** Cuando un concepto de C# se puede reconstruir en Rust *sin mirar*, y se puede decir qué se deformó por la lente, el concepto quedó aprendido.

## El ejercicio "de memoria" (sin boceto)

Para cada concepto de C# que llegue a este repo:

1. **Observar la forma.** Leer el C# original y escribir en una frase la *intención*, no el código.
2. **Cerrar la referencia.** Escribir el Rust sin mirar el C#.
3. **Dejar que el compilador revise el volumen.** Cada error es una línea de perspectiva incoherente. Entender por qué, no solo silenciarlo.
4. **Comparar las proyecciones.** Poner C# y Rust lado a lado y anotar qué se conservó, qué cambió, qué desapareció y qué apareció (sección 6).
5. **Cambiar la lente.** Repetir el ejercicio desde otra perspectiva: el mismo concepto en el repo hermano **CSharpToTypeScript**.

> *El dibujo de memoria no es memoria de dibujos: es comprensión de formas. Programar en un lenguaje nuevo tampoco es recordar sintaxis: es comprensión de ideas.*
