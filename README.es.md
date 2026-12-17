<p align="center"><img src="assets/logo.svg" width="110" alt="ARA 1319 logo"></p>

# ARA 1319 · Atelier de Archivos Personales

**Una mesa de collage para las historias que guarda tu archivo.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

ARA 1319 convierte un archivo personal en un proyecto de creación: dados fragmentos del catálogo (cartas, fotos, mapas, recetas, billetes, tejidos) y un número de huecos, selecciona con avidez el conjunto con la mezcla más rica de tipos, temas, épocas y colores, señala fragmentos de derechos desconocidos y escribe un plan de montaje paso a paso.

## Qué hace

- Selección voraz por variedad de tipo, tema, época y color
- Avisos de derechos desconocidos y huecos vacíos antes de pegar nada
- Resumen de paleta y materiales, más un plan de montaje
- Panel, CLI y README trilingües EN/PT/ES; API local en 127.0.0.1:13190

## Cómo funciona la puntuación

Cada candidato gana puntos por lo que aporta de nuevo: tipo 30, tema 30, color 15, época 15, derechos conocidos 10. El atelier elige repetidamente el fragmento utilizable de mayor ganancia hasta llenar los huecos; los empates se resuelven por el título, así que el plan es determinista.

## Demostración sin conexión

La demostración es determinista y sin conexión: datos ficticios fijos, fecha de referencia fija (2026-12-17). Nunca toca la red.

| Fragmento de la demostración | Resultado |
|---|---|
| Grandmother's letter fragment | selected |
| Hand-drawn street map | selected |
| Mountain postcard | selected — rights unknown |
| Brass key rubbing | not usable |

![El panel local](assets/print.png)

![Gráfico generado por el propio código](assets/grafico.svg)

## Cómo ejecutarlo

```sh
./bin/ara1319 demo            # deterministic offline demo (JSON)
./bin/ara1319 plan exemplo/fragmentos.json   # analyse your own file
./bin/ara1319 grafico assets/grafico.svg
./bin/ara1319 serve           # http://127.0.0.1:13190
./bin/ara1319 --version
make check                   # tests + chart diff + demo + example
```

El panel es trilingüe (EN por defecto, selector PT/ES con preferencia guardada) y la CLI acepta `--lang en|pt|es` para notas y detalles.

## Formato de entrada

`{"slots": 6, "fragments": [...]}` (o un array simple, 6 huecos por defecto). Cada fragmento: `id`, `title`, `kind`, `theme`, `era`, `color`, `rightsKnown`, `usable`.

```json
{
  "slots": 6,
  "fragments": [
    {
      "id": "carta",
      "title": "Grandmother's letter fragment",
      "kind": "letter",
      "theme": "migration",
      "era": "1950s",
      "color": "sepia",
      "rightsKnown": true,
      "usable": true
    },
    {
      "id": "foto-porto",
      "title": "Harbour photograph",
      "kind": "photo",
      "theme": "work",
      "era": "1960s",
      "color": "silver",
      "rightsKnown": true,
      "usable": true
    },
    {
      "id": "mapa",
      "title": "Hand-drawn street map",
      "kind": "map",
      "theme": "city",
      "era": "1970s",
      "color": "blue",
      "rightsKnown": true,
      "usable": true
    },
    {
      "id": "receita",
      "title": "Orange cake recipe card",
      "kind": "recipe",
      "theme": "food",
      "era": "1970s",
      "color": "mustard",
      "rightsKnown": true,
      "usable": true
    },
    {
      "id": "bilhete",
      "title": "Ship ticket stub",
      "kind": "ticket",
      "theme": "migration",
      "era": "1960s",
      "color": "red",
      "rightsKnown": false,
      "usable": true
    },
    {
      "id": "tecido",
      "title": "Apron fabric swatch",
      "kind": "fabric",
      "theme": "home",
      "era": "1980s",
      "color": "green",
      "rightsKnown": true,
      "usable": true
    },
    {
      "id": "diario",
      "title": "School diary page",
      "kind": "diary",
      "theme": "school",
      "era": "1980s",
      "color": "violet",
      "rightsKnown": true,
      "usable": true
    },
    {
      "id": "postal",
      "title": "Mountain postcard",
      "kind": "postcard",
      "theme": "travel",
      "era": "2000s",
      "color": "teal",
      "rightsKnown": false,
      "usable": true
    },
    {
      "id": "chave",
      "title": "Brass key rubbing",
      "kind": "object",
      "theme": "home",
      "era": "unknown",
      "color": "brass",
      "rightsKnown": true,
      "usable": false
    }
  ]
}
```

## API local

| Route | Description |
|---|---|
| `GET /` | Trilingual dashboard (EN default, PT/ES selector, preference saved) |
| `GET /api/health` | `{"ok":true,"agente":"ara1319","porta":13190}` |
| `GET /api/demo?lang=en\|pt\|es` | Deterministic demo result |
| `POST /api/plan?lang=en\|pt\|es` | Analyse a JSON body in the input format |

## Pruebas

```sh
make test
```

Las pruebas cubren la puntuación del núcleo, la validación, la demostración determinista, el gráfico, la API local y los tres idiomas (diccionarios EN/PT/ES con claves idénticas, selector de idioma con preferencia guardada y los tres README enlazados).

## Privacidad

El servidor escucha solo en `127.0.0.1`. Sin telemetría, sin CDN, sin llamadas externas, cero dependencias: solo la biblioteca estándar. Tus datos se quedan en tu máquina.

## Límites honestos

La variedad es una heurística, no gusto: el plan no juzga composición, significado ni sensibilidades familiares, y `rightsKnown` es solo lo que registraste: no es asesoramiento legal. Trabaja con copias/escaneos de los originales, nunca pegues la única copia de nada.

## Licencia

MIT: consulta [LICENSE](LICENSE).
