# NOTICE — Kuali-Care

Required Notice: Copyright (c) 2026 G. Sanchez, C. García, J. A. Solís. Kuali-Care.

---

<a name="español"></a>

> **Español** | [_English_](#english)

### Autoría

Los titulares de derechos del software están identificados en el aviso
`Required Notice` al inicio de este documento.

### Atribución y trabajos derivados

Se anima a la modificación y reutilización no comercial —incluida la
adaptación a otras comunidades de lenguas indígenas— siempre que los
proyectos derivados:

1. Conserven el aviso `Required Notice` anterior, junto con el archivo
   `LICENSE` (PolyForm Noncommercial 1.0.0) y este `NOTICE`.
2. Indiquen los cambios significativos realizados sobre el original.
3. Atribuyan el origen en su documentación y en cualquier sección «Acerca»
   visible al usuario como: _«Basado en Kuali-Care (Sanchez, García,
   Solís)»_.
4. No utilicen el nombre de los autores ni el de Kuali-Care para respaldar
   productos derivados sin permiso explícito.
5. Mantengan la restricción no comercial de la licencia original.

Estas condiciones de uso exceden los requisitos mínimos de PolyForm
Noncommercial 1.0.0. Son condiciones adicionales fijadas por los autores
del proyecto y conviene someterlas a revisión jurídica antes de tratarlas
como cláusulas contractuales definitivas. En cambio, la licencia sí
exige expresamente conservar el `Required Notice`.

### Fuentes y materiales de terceros

**Dependencias de software** (crates de Rust, paquetes npm, herramientas
Python): conservan sus propias licencias; nada en este repositorio las
modifica ni las sustituye.

**Corpus paralelo wixárika–español** — usado únicamente para entrenamiento
experimental interno; ningún dato ni código de estos repositorios se
redistribuye en esta versión:

- `pywirrarika/wixarika-spanish` (Wixarika–Spanish parallel corpus):
  licencia **CC BY-NC-SA 4.0**.
- `pywirrarika/wixarikacorpora` (Wixarika language corpora): archivos
  principales, incluidos `dictionary.wixes` y `corpora.wixes`, bajo
  **CC BY-NC 4.0**; `largecorpus.wixes` y sus derivados bajo
  **CC BY-NC-SA 4.0**.

Si en el futuro se incluye material derivado de estos corpus, se conservará
la atribución y las condiciones de cada licencia correspondiente, sin
aplicar sobre ellos la licencia de Kuali-Care.

**Cita académica asociada** (solicitada por ambos repositorios):

> Mager, M., Carrillo, D., & Meza, I. (2018). Probabilistic Finite-State
> morphological segmenter for Wixarika (huichol) language. _Journal of
> Intelligent & Fuzzy Systems, 34_(5), 3081–3087. IOS Press.
> DOI: [10.3233/JIFS-169492](https://doi.org/10.3233/JIFS-169492)

**Otras fuentes lingüísticas utilizadas durante la investigación interna y
NO redistribuidas en esta versión** (condición de redistribución no
verificada):

- Léxico académico wixárika–español (diccionario Grimes–McIntosh /
  Pueblos Originarios), base del diccionario curado.
- Folletos de salud pública de CONAMED / Secretaría de Cultura
  (Wixárika–Español, texto paralelo usado en la curación).
- Modelos estadísticos derivados de los datos anteriores (clase
  «generado a partir de varias fuentes»): tampoco se distribuyen.

**Recursos lingüísticos y de demostración incluidos** — de autoría del
equipo:

- **Perfil ortográfico Wixárika** (`data/language-profiles/hch.json`):
  especificación operativa elaborada para Kuali-Care, tomando como
  referencia el trabajo de Mager et al. (2018) citado arriba. Sus
  metadatos identifican el recurso «Pueblos Originarios, Alfabeto Huichol.
  Pronunciación» y los elementos ortográficos excluidos durante la
  migración léxica. No incluye el diccionario completo Grimes–McIntosh ni
  sus 2,421 traducciones.
- **Reglas del español** (`data/master/es-rules.json`,
  `data/packages/kuali-es-rules-v1.0.0.json` y
  `src-tauri/resources/es-rules.json`): recursos de normalización y
  procesamiento del español elaborados para Kuali-Care.
- **Datos sintéticos Nayeeri** (`data/master/lexicon-nay.json` y
  `data/packages/kuali-lexicon-nay-v1.0.0.json`): recursos de demostración
  creados por el equipo. No representan vocabulario ni traducciones reales
  de la lengua Nayeeri.

### Alcance de los derechos

La licencia de Kuali-Care se aplica únicamente a los materiales originales
del software que están bajo los derechos de sus autores. No concede
derechos sobre corpus, datos ni recursos de terceros, y estos conservan su
propio régimen de derechos. La aplicación no afirma que el corpus esté
cubierto por la licencia del software.

---

<a name="english"></a>

> **English** | [_Español_](#español)

### Authorship

The software rights holders are identified in the `Required Notice` at the
top of this document.

### Attribution and derivative works

Non-commercial modification and reuse are encouraged — including adaptation
for other indigenous-language communities — provided that derivative
projects:

1. Keep the `Required Notice` above, along with the `LICENSE` file
   (PolyForm Noncommercial 1.0.0) and this `NOTICE`.
2. State the significant changes made to the original.
3. Attribute the origin in their documentation and in any user-visible
   "About" section as: _"Based on Kuali-Care (Sanchez, García, Solís)"_.
4. Do not use the authors' or the Kuali-Care name to endorse derived
   products without explicit permission.
5. Preserve the non-commercial restriction of the original license.

These terms of use exceed the minimum requirements of PolyForm
Noncommercial 1.0.0. They are additional terms established by the
project authors and should be reviewed by legal counsel before being
treated as definitive contractual clauses. The license, however,
does expressly require that the `Required Notice` be retained.

### Third-party sources and materials

**Software dependencies** (Rust crates, npm packages, Python tooling)
remain under their own licenses; nothing in this repository modifies or
replaces them.

**Wixárika–Spanish parallel corpora** — used only for internal
experimental training; no data or code from these repositories is
redistributed in this release:

- `pywirrarika/wixarika-spanish` (Wixarika–Spanish parallel corpus):
  licensed under **CC BY-NC-SA 4.0**.
- `pywirrarika/wixarikacorpora` (Wixarika language corpora): main files,
  including `dictionary.wixes` and `corpora.wixes`, under **CC BY-NC 4.0**;
  `largecorpus.wixes` and its derivatives under **CC BY-NC-SA 4.0**.

Should derived material from these corpora be included in the future, the
attribution and the conditions of each corresponding license will be
preserved, without applying the Kuali-Care license to them.

**Associated academic citation** (requested by both repositories):

> Mager, M., Carrillo, D., & Meza, I. (2018). Probabilistic Finite-State
> morphological segmenter for Wixarika (huichol) language. _Journal of
> Intelligent & Fuzzy Systems, 34_(5), 3081–3087. IOS Press.
> DOI: [10.3233/JIFS-169492](https://doi.org/10.3233/JIFS-169492)

**Other linguistic sources used during internal research and NOT
redistributed in this release** (redistribution status not verified):

- The academic Wixárika–Spanish lexicon (Grimes–McIntosh / Pueblos
  Originarios dictionary), basis of the curated dictionary.
- CONAMED / Secretaría de Cultura public-health brochures
  (Wixárika–Spanish parallel text used for curation).
- Statistical models derived from the sources above ("generated from
  multiple sources" class): not distributed either.

**Included linguistic and demonstration resources** — authored by the
team:

- **Wixárika orthographic profile** (`data/language-profiles/hch.json`):
  operational specification developed for Kuali-Care, taking the work of
  Mager et al. (2018) cited above as a reference. Its metadata identify
  the resource "Pueblos Originarios, Alfabeto Huichol. Pronunciación" and
  the orthographic elements excluded during lexical migration. It does not
  include the full Grimes–McIntosh dictionary or its 2,421 translations.
- **Spanish rules** (`data/master/es-rules.json`,
  `data/packages/kuali-es-rules-v1.0.0.json` and
  `src-tauri/resources/es-rules.json`): normalization and processing
  resources for Spanish, developed for Kuali-Care.
- **Synthetic Nayeeri data** (`data/master/lexicon-nay.json` and
  `data/packages/kuali-lexicon-nay-v1.0.0.json`): demonstration resources
  created by the team. They do not represent real Nayeeri vocabulary or
  translations.

### Scope of rights

The Kuali-Care license applies only to the original software materials
under the rights of its authors. It grants no rights over corpora, data or
third-party resources, which keep their own rights regime. The application
does not claim that the corpus is covered by the software license.
