// Réplica en Rust de csharwarroom_/src/Warroom.App/Program.cs
//
// C# no avisa de tipos públicos sin usar; Rust sí (dead_code). Como este archivo es un
// catálogo de conceptos, se silencia ese aviso para todo el crate.
#![allow(dead_code)]

use std::fmt;

// algo real es aquello que tiene existencia objetiva,
// verdadera o efectiva, independientemente de si lo imaginamos o no

// lo tangible, concreto o comprobable
// verdadero, auténtico, existente, tangible, concreto, verídico

// algo abstracto es un concepto, idea o cualidad que no tiene existencia física ni puede
// tocarse, y que se entiende separando mentalmente sus rasgos esenciales de lo material

// `namespace HelloWorld` + `class Program` → módulos. En Rust no hace falta una clase
// contenedora: los tipos viven directamente en un módulo.
mod hello_world {
    use super::fmt;

    // ───────────────────────────── Interfaces → traits ─────────────────────────────

    // se distingue por no tener cuerpo físico ni ubicación
    // en el espacio-tiempo, existe como concepto, relación, regla o estructura que se
    // comprende mediante el pensamiento
    //
    // `interface` → `trait`. `int` → `i32`. Los métodos reciben `&self` de forma explícita.
    pub trait AlgoAbstracto {
        fn inmaterialidad(&self) -> i32;
        // no ocupa espacio ni está hecho de materia o energía

        fn separacion_de_los_detalles(&self) -> i32;
        // se construye tomando únicamente lo esencial de varios
        // casos y dejando fuera lo irrelevante

        fn dependencia_un_soporte(&self) -> i32;
        // para comunicarse opera o necesita una representación concreta:
        // lenguaje, símbolos, diagramas, código o neuronas

        fn validez_estructural_logica(&self) -> i32;
        // no se comprueba chocando con ello, sino verificando
        // su coherencia interna dentro de un sistema de reglas

        fn reutilizacion_generalidad(&self) -> i32;
        // un mismo concepto abstracto puede aplicarse a infinitos
        // casos particulares sin agotarse ni cambiar de definición
    }

    // `interface AlgoAbstractoHijo : AlgoAbstracto` → supertrait: `trait Hijo: Padre`.
    // Acumula los contratos del trait base sin obligación de implementarlos.
    pub trait AlgoAbstractoHijo: AlgoAbstracto {
        // Sin implementación obligatoria: IGUAL que en C#. El supertrait no implementa nada
        // del padre; quien implemente AlgoAbstractoHijo deberá escribir además
        // `impl AlgoAbstracto for Tipo`, en un bloque aparte.

        // Herencia múltiple permitida: IGUAL. `trait Hijo: A + B + C`.

        // Consistencia de accesibilidad: MÁS PERMISIVO que C#. Un `pub trait` con un
        // supertrait privado compila; Rust solo emite la advertencia `private_bounds`
        // (verificado con rustc 1.101).

        // Ocultamiento de miembros (`new`): NO EXISTE. Si el hijo declara un método con el
        // mismo nombre que el padre, los dos conviven y llamar `x.m()` es ambiguo (error E0034).
        // Hay que elegir con sintaxis completa: `<Tipo as AlgoAbstractoHijo>::m(&x)`.

        // Implementación por defecto (C# 8): existe desde siempre (métodos con cuerpo en el
        // trait). DIFERENCIA: el trait hijo NO puede reescribir el método por defecto del
        // padre ni volverlo abstracto; eso solo lo decide el `impl` del tipo concreto.

        // Sin ciclos de herencia: IGUAL. `trait Ciclo: Ciclo {}` es el error E0391.
    }

    // Algo real se distingue por existir con independencia de quien lo piense:
    // otros pueden verificarlo, produce efectos y resiste a la fantasía.
    pub trait AlgoReal {
        fn independencia(&self) -> i32;
        // sigue existiendo aunque no lo estés mirando o pensando en este momento

        fn verificabilidad_intersubjetiva(&self) -> i32;
        // otras personas pueden observarlo, medirlo o coincidir en su existencia
        // bajo condiciones parecidas

        fn efectos_consecuencias(&self) -> i32;
        // interactúa con los demás, deja huella y produce resultados
        // (no es solo un deseo o una ilusión pasajera)

        fn continuidad_cambio(&self) -> i32;
        // mantiene cierta identidad o estructura base,
        // pero también puede transformarse con el tiempo

        fn resistencia_fantasia(&self) -> i32;
        // no cambia a voluntad por capricho mental; si chocas con ello, responde
    }

    // ───────────────────────────── Clases → structs ─────────────────────────────

    // Las clases en C# gobiernan el estado, la memoria en el heap y la cadena de herencia.
    // En Rust un `struct` gobierna el estado, pero NO decide el heap ni tiene herencia.
    //
    // stack → metódico, estricto, ordenado y delgado; LIFO (Last In, First Out).
    //   En Rust un struct vive en el stack POR DEFECTO (en C# solo los `struct`).
    //   Un desbordamiento aborta el proceso con "stack overflow".
    // heap → dinámico; en C# lo limpia el Garbage Collector.
    //   En Rust NO HAY GC: se pide heap explícitamente (`Box`, `Vec`, `String`) y se libera
    //   de forma determinista cuando el dueño sale de ámbito (ownership + `Drop`).
    pub struct Clase1;
    // Herencia simple: NO EXISTE herencia de structs. Se usa composición y traits;
    //   un tipo puede implementar muchos traits (como las interfaces de C#).

    // Sin ciclos: un struct no puede contenerse a sí mismo por valor (tamaño infinito, E0072);
    //   hace falta indirección: `Box<Self>`.

    // Clases abstract: NO EXISTEN. La parte "contrato" va en un trait y la parte "estado"
    //   en un struct que se compone (ver ObraArte más abajo).

    // Sellado y estático: todo struct es final (no se puede heredar de él). Un "static class"
    //   es simplemente un módulo con funciones y constantes.

    // Polimorfismo (virtual, override, new): `dyn Trait` da despacho dinámico (vtable); los
    //   genéricos dan despacho estático. `new` (ocultar) ≈ un método propio del struct con el
    //   mismo nombre que el del trait: decide el tipo de la variable.

    // Consistencia de accesibilidad: `pub` por módulo; exponer un tipo privado en una firma
    //   pública produce advertencias (`private_interfaces`).

    // Constructores y orden de arranque: NO HAY constructores. Una función asociada `new`
    //   (convención) construye el struct de una sola vez, con todos sus campos.

    // Estado, identidad y liberación: los structs se comparan por VALOR si derivan
    //   `PartialEq`; no hay identidad por referencia implícita. Liberar recursos → `Drop`,
    //   que se llama siempre y de forma determinista (no hace falta `using`).

    // ───────────────────────────── ObraArte ─────────────────────────────

    // `abstract class ObraArte` mezcla estado (precio, nombre, autor) y contrato
    // (Apreciacion). Rust separa las dos cosas:
    //   1) el ESTADO común, en un struct que se compone;
    //   2) el CONTRATO, en un trait.
    //
    // `decimal` no existe en la biblioteca estándar de Rust: aquí se usa f64. Para dinero real
    // se usaría el crate `rust_decimal` o centavos en un entero.
    #[derive(Debug, Default, Clone, PartialEq)]
    pub struct DatosObra {
        pub precio: f64,    // `public decimal precio = 0;`
        pub nombre: String, // `public string nombre { get; set; } = string.Empty;`
        pub autor: String,  // `public string autor { get; set; } = string.Empty;`
    }

    pub trait ObraArte {
        fn datos(&self) -> &DatosObra;
        fn datos_mut(&mut self) -> &mut DatosObra;

        // `public abstract string Apreciacion { get; set; }` → Rust no tiene propiedades:
        // un par de métodos (lectura y escritura) sin cuerpo.
        //
        // C# CS8050: una propiedad abstracta no puede tener inicializador. En Rust la
        // pregunta ni se plantea: un trait no guarda estado.
        fn apreciacion(&self) -> String;
        fn set_apreciacion(&mut self, valor: String);
    }

    // `public override string ToString()` → implementar `Display` UNA vez para cualquier obra.
    // `{precio:F2}` → `{:.2}`.
    impl fmt::Display for dyn ObraArte + '_ {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let d = self.datos();
            write!(f, "El autor {} creo la obra {}: {:.2}", d.autor, d.nombre, d.precio)
        }
    }

    // "las clases abstractas no están obligadas a implementar nada de otra clase abstracta"
    // → un supertrait tampoco implementa nada del trait base.
    //
    // DIFERENCIA: en C#, ObraArteAbstracta SÍ reescribe Apreciacion (lanzando
    // NotImplementedException). Un trait hijo de Rust NO puede dar cuerpo a un método del
    // trait padre: esa decisión le corresponde siempre al tipo concreto.
    pub trait ObraArteAbstracta: ObraArte {
        // la apreciación es abstracta para obras tangibles o no tangibles
    }

    // `public class ObraArteNoAbstracta : ObraArte` → struct concreto + `impl ObraArte`.
    #[derive(Debug, Default)]
    pub struct ObraArteNoAbstracta {
        datos: DatosObra, // composición: la "parte base" vive en un campo
    }

    impl ObraArte for ObraArteNoAbstracta {
        fn datos(&self) -> &DatosObra { &self.datos }
        fn datos_mut(&mut self) -> &mut DatosObra { &mut self.datos }

        // `throw new NotImplementedException()` → `todo!()`: compila y, si se llama,
        // detiene el programa con un panic "not yet implemented".
        fn apreciacion(&self) -> String { todo!() }
        fn set_apreciacion(&mut self, _valor: String) { todo!() }
    }

    // `public ObraArte() { }` (constructor vacío) → `#[derive(Default)]` arriba:
    // `ObraArteNoAbstracta::default()` crea la obra con precio 0 y textos vacíos.
}

use hello_world::*;

// `public static void Main(string[] args)` → `fn main()`.
// Los argumentos no se reciben como parámetro: se leen con `std::env::args()`.
fn main() {
    println!("Hello, world!");

    // C# CS1955: `ObraArte obraArte = ObraArteAbstracta();` (usar un tipo como método).
    // En Rust, `ObraArteAbstracta` es un trait: no se puede instanciar ni llamar.

    // Sí se puede instanciar, porque ObraArteNoAbstracta es un tipo concreto.
    // `ObraArte obraArte = new ...` → la variable de "tipo base" es un objeto de trait en el heap.
    let _obra_arte: Box<dyn ObraArte> = Box::new(ObraArteNoAbstracta::default());
}
