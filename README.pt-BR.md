<p align="center"><img src="assets/logo.svg" width="110" alt="ARA 1319 logo"></p>

# ARA 1319 · Ateliê de Arquivos Pessoais

**Uma mesa de colagem para as histórias que seu arquivo guarda.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

O ARA 1319 transforma um arquivo pessoal em projeto de criação: dados fragmentos do catálogo (cartas, fotos, mapas, receitas, bilhetes, tecidos) e um número de espaços, ele seleciona com ganância o conjunto com a mistura mais rica de tipos, temas, épocas e cores, sinaliza fragmentos de direitos desconhecidos e escreve um plano de montagem passo a passo.

## O que faz

- Seleção gananciosa por variedade de tipo, tema, época e cor
- Avisos de direitos desconhecidos e espaços vazios antes de colar qualquer coisa
- Resumo de paleta e materiais, mais um plano de montagem
- Painel, CLI e READMEs trilíngues EN/PT/ES; API local em 127.0.0.1:13190

## Como funciona a pontuação

Cada candidato ganha pontos pelo que traz de novo: tipo 30, tema 30, cor 15, época 15, direitos conhecidos 10. O ateliê escolhe repetidamente o fragmento utilizável de maior ganho até encher os espaços; empates são resolvidos pelo título, então o plano é determinístico.

## Demonstração offline

A demonstração é determinística e offline: dados fictícios fixos, data de referência fixa (2026-12-17). Nunca toca a rede.

| Fragmento da demonstração | Resultado |
|---|---|
| Grandmother's letter fragment | selected |
| Hand-drawn street map | selected |
| Mountain postcard | selected — rights unknown |
| Brass key rubbing | not usable |

![O painel local](assets/print.png)

![Gráfico gerado pelo próprio código](assets/grafico.svg)

## Como rodar

```sh
./bin/ara1319 demo            # deterministic offline demo (JSON)
./bin/ara1319 plan exemplo/fragmentos.json   # analyse your own file
./bin/ara1319 grafico assets/grafico.svg
./bin/ara1319 serve           # http://127.0.0.1:13190
./bin/ara1319 --version
make check                   # tests + chart diff + demo + example
```

O painel é trilíngue (EN padrão, seletor PT/ES com preferência salva) e a CLI aceita `--lang en|pt|es` para notas e detalhes.

## Formato de entrada

`{"slots": 6, "fragments": [...]}` (ou um array puro, padrão 6 espaços). Cada fragmento: `id`, `title`, `kind`, `theme`, `era`, `color`, `rightsKnown`, `usable`.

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

## Testes

```sh
make test
```

Os testes cobrem a pontuação do núcleo, a validação, a demonstração determinística, o gráfico, a API local e os três idiomas (dicionários EN/PT/ES com chaves idênticas, seletor de idioma com preferência salva e os três READMEs linkados).

## Privacidade

O servidor escuta só em `127.0.0.1`. Sem telemetria, sem CDN, sem chamadas externas, zero dependências — só a biblioteca padrão. Seus dados ficam na sua máquina.

## Limites honestos

Variedade é heurística, não gosto: o plano não julga composição, significado nem sensibilidades familiares, e `rightsKnown` é só o que você registrou — não é orientação jurídica. Trabalhe com cópias/digitalizações dos originais, nunca cole a única cópia de nada.

## Licença

MIT — veja [LICENSE](LICENSE).
