# 📋 Backlog de CogniFlow

Estado del proyecto: **En desarrollo inicial - Sistema de proyectos en implementación**  
Última actualización: 2025-09-02

---

## 🎯 Backlog completo

| ID | Tarea | Estado | Notas |
|----|-------|--------|-------|
| T0 | Inicializar proyecto (git, rust, tauri) | ✅ Hecho | Con errores iniciales de entorno |
| T1 | Integrar Tauri (headless) | ✅ Hecho | App sin ventana, lista para background |
| T2 | Detectar ventana activa | ✅ Hecho | Usando `windower` |
| T3 | Implementar Activity Scorer | ✅ Hecho | Puntaje de enfoque (0-100) |
| T4 | Captura inteligente de pantalla | ✅ Hecho | Condiciones: enfoque, app, frecuencia |
| T5 | Analizar screenshot con Ollama + LLaVA | 🔧 En desarrollo | Esperando compilación estable |
| T6 | Crear episodios cognitivos | 🔧 En desarrollo | Segmentación por propósito |
| T7 | Generar embeddings con `bge-small` | ⏳ Pendiente | Requiere Ollama |
| T8 | Almacenar episodios en SQLite | ✅ Hecho | Sistema vectorial integrado |
| T9 | Búsqueda semántica (`search`) | ✅ Hecho | Búsqueda avanzada con filtros |
| T10 | Comando `replay` mejorado | ✅ Hecho | Línea temporal con filtros y estadísticas |
| T11 | Restauración proactiva | ✅ Hecho | Detección de inactividad y ayuda contextual |
| T12 | Comandos CLI (`suggest`, `replay`, etc.) | ✅ Hecho | `clap` + parsing |
| T13 | Feedback del usuario | ✅ Hecho | ✅ ❌ ✏️ |
| T14 | Afinamiento de prompts con feedback | ✅ Hecho | Ajuste dinámico |
| T15 | Proyectos y handoff | 🔧 En desarrollo | `project switch`, `handoff email` |

---

## 🔍 Estado actual

### ✅ Completado
- Estructura de proyecto
- Integración de Tauri
- Detección de ventana activa
- Puntaje de enfoque
- Captura condicional de pantalla
- **Reemplazo de LanceDB por sqlite-vec** (T07)
  - Sistema vectorial estable y ligero
  - API unificada para embeddings
  - Compilación sin errores protoc/arrow
- **Almacenamiento automático de embeddings** (T08)
  - Integración VectorStore con episodios cognitivos
  - Generación automática de embeddings para ambos flujos
  - Búsqueda semántica funcional
- **Búsqueda semántica avanzada** (T09)
  - Presentación mejorada con contexto visual
  - Filtros por sentimiento, tipo y tiempo
  - Algoritmo de ranking optimizado
  - Sistema de ayuda integrado
- **Comando replay mejorado** (T10)
  - Línea de tiempo agrupada por días
  - Cálculo automático de duraciones
  - Filtros avanzados (sentimiento, tipo, tiempo)
  - Formato compacto vs detallado
  - Estadísticas integradas
- **Restauración proactiva** (T11)
  - Detección automática de períodos de inactividad
  - Ayuda contextual al retomar actividad
  - Comandos status y restore para gestión manual
  - Sugerencias inteligentes basadas en contexto previo
  - Sistema resiliente con fallbacks
- **Comandos CLI avanzados y onboarding** (T12)
  - Comando summary con formatos standup y weekly
  - Sistema de onboarding para nuevos usuarios
  - Comando help mejorado y comando version
  - Configuraciones básicas accesibles vía CLI
  - Sistema CLI más completo y user-friendly
- **Sistema de feedback del usuario** (T13)
  - Comandos `feedback` implementados con tipos positivo/negativo/comentario
  - Almacenamiento persistente en base de datos SQLite
  - Integración completa con sistema de episodios cognitivos
- **Afinamiento de prompts con feedback** (T14)
  - Sistema de análisis de feedback funcional
  - Refinamiento dinámico de parámetros de búsqueda
  - Comando `feedback-stats` para visualizar estadísticas

### 🔧 En desarrollo
- **Análisis visual con LLaVA** (T06)
  - Integración con Ollama pendiente
- **Sistema de proyectos y handoff** (T15)
  - Comandos `project` implementados (create, switch, list)
  - Estructura de datos para proyectos
  - Asociación de episodios con proyectos

### ⏳ Pendiente
- Handoff por email

---

## 🛠️ Próximos pasos

1. **T15: Continuar implementando handoff**
   - Implementar funcionalidad de handoff por email
   - Comando `handoff` para compartir contexto

---

> Este documento se actualizará tras cada milestone alcanzado.