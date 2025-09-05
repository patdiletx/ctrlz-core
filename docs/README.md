# 🧠 ctrlz

> *"Tu mente tiene un `ctrl+z`."*

App de escritorio que **restaura tu contexto cognitivo** tras interrupciones, usando **IA local** y análisis multimodal.

---

## 🚀 Características

- 🔄 Restauración proactiva del hilo de pensamiento
- 🔍 Búsqueda semántica: `ctrlz search "cómo reiniciar el contenedor"`
- 📅 Línea de tiempo: `ctrlz replay`
- 📊 Puntaje de enfoque (0-100)
- 🧩 Episodios cognitivos por propósito
- ✅ Feedback del usuario para mejorar IA local
- 🔐 100% local, sin nube, sin datos sensibles

---

## 📥 Instalación

```bash
# Con cargo (requiere Rust)
cargo install ctrlz

# Con npm (fácil acceso)
npm install -g ctrlz

# Con Homebrew (macOS)
brew install tu-usuario/ctrlz/ctrlz

🤖 Modelos requeridos (Ollama)
ollama run llava:7b
ollama run bge-small

ctrlz replay
ctrlz search "error de login"
ctrlz summary --format standup
ctrlz feedback 123 positive

📄 Licencia
MIT – Código abierto, privacidad por diseño.


---

## 📁 Estructura del repositorio público
github.com/tu-usuario/ctrlz
├── src/
│ ├── main.rs
│ ├── activity_scorer.rs
│ ├── visual/
│ │ ├── capture.rs
│ │ └── analyzer.rs
│ └── memory/
│ ├── cognitive.rs
│ ├── storage.rs
│ └── search.rs
├── docs/
│ ├── 01-que-es-ctrlz.md
│ ├── 02-backlog.md
│ └── 03-tareas.md
├── Cargo.toml
├── tauri.conf.json
├── README.md
└── LICENSE


> ✅ No incluyas:
> - Código de dashboard GUI
> - Sistema de licencias
> - Webhooks de pago
> - Configuraciones de backend premium

---

## 🔐 Paso 2: Repositorio privado (`ctrlz-pro`)

Este será tu **producto premium**.

### 📁 Estructura sugerida

github.com/tu-empresa/ctrlz-pro
├── gui/ # Dashboard en Tauri + React
├── sync/ # Sincronización E2EE
├── licensing/ # Sistema de licencias + webhooks
├── integrations/ # Notion, Obsidian, Slack
├── payments/ # Mercado Pago, Khipu, cripto
├── docs/ # Documentación interna
└── README.md


> Este repositorio es para ti, tu equipo o clientes enterprise.

---

## 🌐 Paso 3: `ctrlz.app` – Tu puerta de entrada

Tu landing debe incluir:

| Página | Contenido |
|-------|----------|
| `/` | Demo, beneficios, video, CTA "Descargar" |
| `/pricing` | Planes: Free, Pro ($5/mes), Team |
| `/docs` | Documentación CLI, guías |
| `/dashboard-demo` | Video del GUI (sin código) |

---

## 📦 Paso 4: Lanzamiento en GitHub

1. Crea el repositorio: `github.com/tu-usuario/ctrlz`
2. Haz push del código público
3. Crea una release `v0.1.0`
4. Añade el badge de CI/CD (opcional)
5. Promociona en redes, foros de Rust, productividad, etc.

---

## ✅ Recomendación final

### Antes de lanzar:
1. ✅ Asegúrate de que el código público **no tenga credenciales ni claves**
2. ✅ Usa `cargo tauri build` para generar binarios limpios
3. ✅ Prueba la instalación con `cargo install ctrlz`
4. ✅ Asegúrate de que `ctrlz.app` esté listo

---

## 📝 Prompt para el agente IA (opcional)

Si quieres que un agente IA prepare el repositorio:

```text
Eres un arquitecto de software Rust. Tu tarea es preparar el repositorio público de ctrlz para lanzamiento.

Pasos:
1. Limpia cualquier referencia a código privado
2. Asegúrate de que `Cargo.toml` y `tauri.conf.json` no tengan datos sensibles
3. Genera un `README.md` profesional (usa el modelo anterior)
4. Crea un release `v0.1.0` con changelog

Entrega:s
- Lista de archivos a incluir en el repositorio público
- Contenido de `README.md`
- Instrucciones para crear el repositorio