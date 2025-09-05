# 🏗️ Arquitectura de ctrlz

## Componentes principales
- **Activity Scorer**: calcula puntaje de enfoque (0-100)
- **Visual Capture**: toma screenshots inteligentes
- **Content Analyzer**: envía a Ollama + LLaVA
- **Memory System**: SQLite + LanceDB
- **Terminal Cognitivo**: CLI proactivo

## Flujo de datos
[Teclado/Mouse] → [Activity Scorer] → ¿Tomar screenshot? → [LLaVA] → [JSON] → [Embedding] → [Episodio] → [CLI]