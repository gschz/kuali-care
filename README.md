<div align="center">
  <img src="assets/logo/kuali-care.svg" alt="Kuali-Care" width="96" />
  <h1>Kuali-Care</h1>
  <p>
    Prototipo offline-first de asistencia a la comunicación
    médica Wixárika–Español.
  </p>
</div>

---

<a name="español"></a>

> **Español** | [_English_](#english)

> [!IMPORTANT]
> **Estado del proyecto: Mantenimiento limitado**
>
> Kuali-Care se publica como una versión de lanzamiento del proyecto desarrollado para ExpoCiencias Nacional 2026. Debido a la disponibilidad limitada del equipo, no se garantiza la continuidad del desarrollo, la publicación de actualizaciones, la corrección de errores ni la atención de solicitudes o contribuciones. El repositorio puede permanecer sin mantenimiento durante periodos prolongados.
>
> **Disponibilidad de los recursos lingüísticos**
>
> Esta publicación contiene el código fuente del proyecto, pero no incluye determinados diccionarios, corpus lingüísticos ni modelos experimentales utilizados durante su desarrollo. Sus condiciones de redistribución no han podido verificarse suficientemente y, por precaución, se mantienen fuera de la publicación pública. Los archivos privados de desarrollo no forman parte de esta publicación.
>
> La licencia de Kuali-Care se aplica exclusivamente a los materiales originales del software que están bajo los derechos de sus autores; no concede derechos sobre corpus, datos o recursos de terceros.
>
> Esta publicación no incluye cartuchos léxicos ni clínicos de Wixárika preinstalados; los recursos integrados correspondientes están vacíos. Por eso, tras una instalación limpia, la aplicación no ofrece traducción al Wixárika lista para usar. Para habilitar esta función, es necesario importar cartuchos compatibles cuyo uso y redistribución estén debidamente autorizados.

### Acerca de

Kuali-Care aborda las barreras de comunicación que pueden surgir durante la atención médica cuando pacientes hablantes de wixárika y personal de salud no comparten una misma lengua. El proyecto explora una herramienta tecnológica accesible que facilite la consulta de términos y expresiones médicas en entornos donde la conectividad a internet puede ser limitada.

Su propósito es contribuir al desarrollo de alternativas digitales que favorezcan una comunicación más inclusiva y respetuosa de la diversidad lingüística.

### Funcionalidades

- **Motor de traducción bidireccional:** componentes de traducción asistida basados en reglas y recursos lingüísticos locales; su cobertura depende de los cartuchos compatibles instalados.
- **Glosario:** búsqueda de términos, filtros por categoría y coincidencia aproximada.
- **Historial local de consultas:** almacenamiento en una base de datos SQLite del propio equipo.
- **Cartuchos de corpus:** importación de paquetes JSON versionados para ampliar o sustituir los recursos lingüísticos disponibles.
- **Perfil ortográfico:** visualización de las convenciones de escritura de la lengua seleccionada.
- **Reglas del español:** normalización de variantes, sinónimos y expresiones relacionadas con síntomas.
- **Motor estadístico experimental:** herramientas independientes para explorar alineamiento bilingüe, traducción por frases y generación de composiciones candidatas.

La disponibilidad y cobertura efectiva de las traducciones dependen de los recursos lingüísticos compatibles que se encuentren instalados.

### Capturas de pantalla

| Inicio                                                    | Nueva Consulta                                              |
| --------------------------------------------------------- | ----------------------------------------------------------- |
| ![Inicio de Kuali-Care](assets/screenshots/01-inicio.png) | ![Nueva Consulta](assets/screenshots/02-nueva-consulta.png) |

| **Glosario**                                    | **Historial local de consultas**                                     |
| ----------------------------------------------- | -------------------------------------------------------------------- |
| ![Glosario](assets/screenshots/03-glosario.png) | ![Historial local de consultas](assets/screenshots/04-historial.png) |

| **Corpus**                                  | **Alfabeto y escritura**                                    |
| ------------------------------------------- | ----------------------------------------------------------- |
| ![Corpus](assets/screenshots/05-corpus.png) | ![Alfabeto y escritura](assets/screenshots/06-alfabeto.png) |

| Configuración del sistema                                             |
| --------------------------------------------------------------------- |
| ![Configuración del sistema](assets/screenshots/07-configuracion.png) |

_Capturas con datos de demostración._

### Tecnología

Rust (Tauri 2) · TypeScript · React 19 · Vite · Tailwind CSS · SQLite (historial local únicamente) · Python 3.12 + `uv` (herramientas de corpus).

### Estado y limitaciones

- Kuali-Care es un prototipo experimental; no cuenta con validación lingüística comunitaria ni validación clínica independiente.
- El software incluye componentes de procesamiento lingüístico y traducción para Wixárika, pero esta publicación no incorpora los corpus completos utilizados durante su desarrollo.
- Las traducciones disponibles dependen de los cartuchos lingüísticos instalados.
- El motor estadístico puede generar composiciones experimentales que no han sido verificadas por hablantes de Wixárika.
- Nayeeri únicamente cuenta con un paquete sintético de demostración; no representa traducciones reales de dicha lengua.
- La aplicación no sustituye a intérpretes profesionales ni debe utilizarse como única fuente para tomar decisiones clínicas.

### ExpoCiencias Nacional 2026

Presentado en ExpoCiencias Nacional 2026 - Nuevo León, México. Proyecto participante TI-S-NAY-601: una experiencia de desarrollo, investigación y presentación de una solución tecnológica orientada a las barreras lingüísticas en la atención médica.

### Licencia y atribución

- Código original: **PolyForm Noncommercial 1.0.0** (ver [`LICENSE`](LICENSE)). Por su restricción no comercial es _source-available_ y **no** es una licencia aprobada por OSI.
- Autores, reglas de atribución para proyectos derivados y avisos de terceros: [`NOTICE.md`](NOTICE.md).
- La licencia del software se aplica únicamente a los materiales originales del proyecto; no concede derechos sobre corpus, datos ni recursos de terceros.

---

<a name="english"></a>

> **English** | [_Español_](#español)

> [!IMPORTANT]
> **Project Status: Limited Maintenance**
>
> Kuali-Care is published as a release snapshot of the project developed for ExpoCiencias Nacional 2026. Due to limited team availability, ongoing development, updates, bug fixes, support and responses to issues or contributions are not guaranteed. The repository may remain unmaintained for extended periods.
>
> **Linguistic Resources Availability**
>
> This release contains the project's source code but excludes certain dictionaries, linguistic corpora and experimental models used during development. Their redistribution permissions have not been sufficiently verified and, as a precaution, they are not included in this public release. Private development files are not part of this publication.
>
> Kuali-Care's software license applies only to original software materials controlled by their respective authors. It does not grant rights to third-party corpora, datasets or other external resources.
>
> This release does not include pre-installed lexical or clinical cartridges for Wixárika; the corresponding built-in resources are empty. Consequently, following a clean installation, the application does not provide ready-to-use translation into Wixárika. To enable this feature, it is necessary to import compatible cartridges for which the use and redistribution have been duly authorized.

### About

Kuali-Care addresses the communication barriers that can arise during medical care when Wixárika-speaking patients and health personnel do not share a common language. The project explores an accessible technology tool to support the consultation of medical terms and expressions in settings where internet connectivity may be limited.

Its purpose is to contribute to the development of digital alternatives that foster more inclusive communication respectful of linguistic diversity.

### Features

- **Bidirectional translation engine:** assisted translation components based on rules and local linguistic resources; its coverage depends on the compatible cartridges installed.
- **Glossary:** term lookup, category filters and approximate matching.
- **Local consultation history:** storage in an on-device SQLite database.
- **Corpus cartridges:** import of versioned JSON packages to extend or replace the available linguistic resources.
- **Orthographic profile:** visualization of the writing conventions of the selected language.
- **Spanish rules:** normalization of variants, synonyms and symptom-related expressions.
- **Experimental statistical engine:** standalone tooling to explore bilingual alignment, phrase translation and candidate composition generation.

Effective translation availability and coverage depend on the compatible linguistic resources installed on the system.

### Screenshots

See the screenshots in the [Capturas de pantalla](#capturas-de-pantalla) section above (captions in Spanish). All captures contain demonstration data only.

### Technology

Rust (Tauri 2) · TypeScript · React 19 · Vite · Tailwind CSS · SQLite (local history only) · Python 3.12 + `uv` (corpus tooling).

### Status & limitations

- Kuali-Care is an experimental prototype; it has no community linguistic validation and no independent clinical validation.
- The software includes language processing and translation components for Wixárika, but this release does not include the full corpora used during development.
- Available translations depend on the linguistic cartridges installed.
- The statistical engine may generate experimental compositions that have not been verified by Wixárika speakers.
- Nayeeri only ships with a synthetic demonstration package; it does not represent real translations of that language.
- The application does not replace professional interpreters and must not be used as the sole source for clinical decisions.

### ExpoCiencias Nacional 2026

Presented at ExpoCiencias National 2026 - Nuevo León, Mexico. Participating project TI-S-NAY-601: an experience of development, research and presentation of a technological solution oriented to linguistic barriers in medical care.

### License & attribution

- Original code: **PolyForm Noncommercial 1.0.0** (see [`LICENSE`](LICENSE)). Due to its non-commercial restriction it is _source-available_ and **not** an OSI-approved license.
- Authorship, attribution rules for derivative projects and third-party notices: [`NOTICE.md`](NOTICE.md).
- The software license applies only to the project's original materials; it grants no rights over corpora, data or third-party resources.
