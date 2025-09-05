# 🧩 Tareas Técnicas de CogniFlow

Este documento contiene **tareas técnicas pequeñas, ejecutables y verificables**.  
Cada tarea está diseñada para que un **agente IA** pueda completarla sin ambigüedad.

**Estado actual**: T15 en progreso ⏳ - Implementando proyectos y handoff
**Próxima tarea**: T15 - Implementar proyectos y handoff

---

## 📌 Sistema de trabajo

1. El agente IA lee esta lista.
2. Toma la primera tarea con estado `⏳ Pendiente`.
3. La ejecuta con precisión.
4. Reporta el resultado.
5. Marca la tarea como `✅ Hecho` y pasa a la siguiente.

---

## 🔧 Lista de tareas técnicas

| ID | Tarea | Estado | Dependencia |
|----|-------|--------|-------------|
| T01 | Crear estructura básica del proyecto | ✅ Hecho | — |
| T02 | Inicializar Tauri (headless) | ✅ Hecho | T01 |
| T03 | Detectar ventana activa con `windower` | ✅ Hecho | T02 |
| T04 | Implementar Activity Scorer (puntaje de enfoque) | ✅ Hecho | T03 |
| T05 | Implementar captura inteligente de pantalla | ✅ Hecho | T04 |
| T06 | Analizar screenshot con Ollama + LLaVA | 🔧 En desarrollo | T05 |
| T07 | Reemplazar LanceDB por sqlite-vec | ✅ Hecho | T06 |
| T08 | Almacenar embeddings en sqlite-vec | ✅ Hecho | T07 |
| T09 | Implementar búsqueda semántica (`search "..."`) | ✅ Hecho | T08 |
| T10 | Implementar comando `replay` (línea de tiempo) | ✅ Hecho | T08 |
| T11 | Implementar restauración proactiva tras inactividad | ✅ Hecho | T10 |
| T12 | Crear comando `summary --format standup` | ✅ Hecho | T08 |
| T13 | Implementar feedback del usuario (✅/❌) | ✅ Hecho | T11 |
| T14 | Afinar prompts con feedback local | ✅ Hecho | T13 |
| T15 | Implementar proyectos y handoff | ⏳ En desarrollo | T14 |

---

## 🚀 Tarea en progreso: T15 – Implementar proyectos y handoff

### 🎯 Objetivo
Implementar un sistema de gestión de proyectos y funcionalidad de handoff para permitir a los usuarios organizar su trabajo en proyectos y transferir contexto.

### 📁 Archivos afectados
- `src/memory/cognitive.rs` (estructura de episodios)
- `src/memory/storage.rs` (almacenamiento de proyectos)
- `src/main.rs` (comandos de proyecto)
- `src/onboarding.rs` (ayuda actualizada)

### 🛠️ Implementación en progreso

1. **Sistema de proyectos:**
   - Estructura de datos para proyectos
   - Comandos CLI: `project create`, `project switch`, `project list`
   - Asociación de episodios con proyectos

2. **Integración con sistema existente:**
   - Actualización de la base de datos para almacenar proyectos
   - Métodos para crear, listar y cambiar proyectos
   - Asociación automática de nuevos episodios con el proyecto actual

3. **Handoff functionality (pendiente):**
   - Sistema para transferir contexto entre proyectos o usuarios
   - Comandos para compartir resúmenes por email

### ✅ Avance actual
- Estructura de datos de proyectos implementada
- Comandos de proyecto funcionales: create, switch, list
- Integración con sistema de almacenamiento
- Actualización de la ayuda del sistema

---

## 🚀 Tarea completada: T14 – Afinar prompts con feedback local

### 🎯 Objetivo
Afinar los prompts y parámetros del sistema basándose en el feedback proporcionado por el usuario para mejorar la calidad de los resultados.

### 📁 Archivos afectados
- `src/memory/search.rs` (refinamiento de búsqueda)
- `src/memory/storage.rs` (estadísticas de feedback)
- `src/main.rs` (comando de estadísticas)

### 🛠️ Implementación realizada

1. **Análisis de feedback:**
   - Sistema para analizar estadísticas de feedback recopilado
   - Comando `cogniflow feedback-stats` para mostrar estadísticas
   - Métodos para obtener feedback asociado a episodios

2. **Refinamiento basado en feedback:**
   - Ajuste dinámico de parámetros de búsqueda según el feedback
   - Modificación del umbral de similitud basado en la proporción de feedback positivo/negativo
   - Sistema de análisis de feedback para determinar parámetros óptimos

3. **Integración con sistema existente:**
   - Nuevos métodos en Storage para obtener estadísticas de feedback
   - Métodos en EmbeddingSearch para análisis y refinamiento
   - Comando `feedback-stats` para visualizar el estado del sistema

### ✅ Resultado
- Sistema de análisis de feedback completamente funcional
- Parámetros de búsqueda ajustables basados en feedback del usuario
- Comando `feedback-stats` para visualizar estadísticas e información del sistema
- Base sólida para futuras mejoras en el ajuste automático de parámetros

---

## 🚀 Tarea completada: T13 – Implementar feedback del usuario (✅/❌)

### 🎯 Objetivo
Implementar un sistema de feedback del usuario para mejorar la calidad de los resultados y afinar los prompts locales basados en la interacción del usuario con los comandos.

### 📁 Archivos afectados
- `src/main.rs` (comando de feedback)
- `src/memory/storage.rs` (almacenamiento de feedback)
- Sistema de ajuste de prompts basado en feedback

### 🛠️ Implementación realizada

1. **Comandos de feedback implementados:**
   - `cogniflow feedback <id> positive` - Marcar resultado como útil
   - `cogniflow feedback <id> negative` - Marcar resultado como no útil
   - `cogniflow feedback <id> comment "<texto>"` - Comentario sobre resultado

2. **Integración con almacenamiento:**
   - Nueva tabla `feedback` en la base de datos SQLite
   - Almacenamiento de feedback asociado con episodios cognitivos específicos
   - Métodos para consultar feedback almacenado

3. **Ajuste de prompts basado en feedback:**
   - Base para sistema de aprendizaje a partir del feedback
   - Sistema preparado para futuras mejoras en ajuste de parámetros

### ✅ Resultado
- Comandos de feedback funcionales y completamente integrados
- Sistema de almacenamiento de feedback operativo
- Base sólida para mejora continua basada en interacción del usuario

✅ Este documento se actualiza tras cada tarea completada.