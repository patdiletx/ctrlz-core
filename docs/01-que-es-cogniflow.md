# 🧠 ctrlz: Tu mente tiene un `ctrl+z`

> *"Restauración de contexto cognitivo con IA local, sin nube, sin compromisos."*

## ¿Qué es?

**ctrlz** es una aplicación de escritorio (Windows, macOS, Linux) diseñada para ayudar a los **trabajadores del conocimiento** a mantener y recuperar su **flujo de pensamiento** después de interrupciones.

Hoy en día, una interrupción promedio nos cuesta **23 minutos** en volver al estado de enfoque. ctrlz reduce ese tiempo a **menos de 30 segundos**.

---

## 💡 Valor clave

> *"Tu mente tiene un `ctrl+z`. No pierdas el hilo de tu pensamiento."*

ctrlz no es un gestor de tareas. Es un **registro pasivo de tu contexto cognitivo**:
- Qué estabas haciendo
- Por qué lo hacías
- Qué emociones tenías
- Qué decisiones clave tomaste

Y lo hace **100% en tu dispositivo**, sin enviar ni almacenar datos sensibles.

---

## 🔍 ¿Cómo funciona?

1. **Monitorea discretamente** tu actividad:
   - Ventana activa
   - Actividad de teclado/mouse
   - Aplicaciones usadas

2. Cuando detecta que estás en modo de trabajo profundo:
   - Toma un **screenshot inteligente** (solo si es relevante)
   - Lo analiza con **IA local (Ollama + LLaVA)**
   - Extrae: propósito, elementos clave, sentimiento, resumen

3. Crea un **episodio cognitivo**:
   - Segmenta tu trabajo por propósito, no por app
   - Guarda solo resúmenes y embeddings

4. Cuando regresas tras una pausa:
   - Detecta que reabres tu terminal
   - Te muestra una sugerencia proactiva:
     > 💡 Estabas refactorizando el servicio de autenticación. Habías decidido usar JWT con refresh tokens.

5. Puedes usar comandos como:
   ```bash
   ctrlz replay
   ctrlz search "dónde vi ese error de login"
   ctrlz summary --format standup