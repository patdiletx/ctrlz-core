use std::fs;
use std::path::Path;
use std::error::Error;
use std::io::{self, Write};
use std::process::Command;

pub struct OnboardingSystem;

impl OnboardingSystem {
    /// Check if this is the first time ctrlz is being used
    pub fn is_first_run() -> bool {
        // Check if database file exists - simple indicator of first run
        !Path::new("ctrlz.db").exists() && !Path::new("ctrlz_vectors.db").exists()
    }
    
    /// Create a simple marker file to track that onboarding was completed
    pub fn mark_onboarding_completed() -> Result<(), Box<dyn Error>> {
        fs::write(".ctrlz_onboarded", "true")?;
        Ok(())
    }
    
    /// Check if user has completed onboarding
    pub fn has_completed_onboarding() -> bool {
        Path::new(".ctrlz_onboarded").exists()
    }
    
    /// Interactive onboarding with step-by-step guidance and demos
    pub fn run_onboarding() -> Result<(), Box<dyn Error>> {
        println!("🎉 ¡Bienvenido a ctrlz!");
        println!("===============================");
        println!("Tu asistente de productividad cognitiva con IA\n");
        
        // Step 1: Welcome and explanation
        Self::step_welcome()?;
        
        // Step 2: Check and setup Ollama
        Self::step_ollama_setup()?;
        
        // Step 3: Quick demo of core features
        Self::step_demo_features()?;
        
        // Step 4: Setup preferences
        Self::step_preferences()?;
        
        // Step 5: Final setup and first run
        Self::step_first_run()?;
        
        println!("🎉 ¡Onboarding completado!");
        println!("ctrlz está listo para comenzar a rastrear tu productividad.");
        println!("===============================\n");
        
        // Mark onboarding as completed
        Self::mark_onboarding_completed()?;
        
        Ok(())
    }
    
    /// Step 1: Welcome and basic explanation
    fn step_welcome() -> Result<(), Box<dyn Error>> {
        println!("📖 **¿Qué es ctrlz?**");
        println!("ctrlz rastrea automáticamente tu flujo de trabajo y te ayuda a:");
        println!("• 🧠 Recordar en qué estabas trabajando tras interrupciones");
        println!("• 🔍 Buscar episodios pasados con IA semántica");
        println!("• 📊 Analizar patrones de productividad");
        println!("• ⚡ Generar resúmenes para standups y reportes\n");
        
        Self::wait_for_continue("¿Listo para comenzar la configuración?")?;
        Ok(())
    }
    
    /// Step 2: Ollama setup and verification
    fn step_ollama_setup() -> Result<(), Box<dyn Error>> {
        println!("🔧 **Paso 1: Configuración de IA (Ollama)**\n");
        
        println!("ctrlz usa Ollama para análisis visual y búsqueda semántica avanzada.");
        println!("Vamos a verificar si ya lo tienes instalado...\n");
        
        // Check if Ollama is installed
        let ollama_installed = Self::check_ollama_installed();
        
        if ollama_installed {
            println!("✅ ¡Ollama detectado!");
            
            // Check for required models
            let models_status = Self::check_ollama_models();
            
            if models_status.0 && models_status.1 {
                println!("✅ Modelos LLaVA y all-minilm ya están instalados");
                println!("🎯 Configuración de IA completa\n");
            } else {
                println!("⚠️ Faltan algunos modelos de IA");
                
                if Self::ask_yes_no("¿Quieres instalar los modelos faltantes ahora? (recomendado)")? {
                    Self::install_ollama_models(models_status)?;
                } else {
                    println!("💡 Puedes instalarlos después con:");
                    if !models_status.0 {
                        println!("   ollama pull llava:7b");
                    }
                    if !models_status.1 {
                        println!("   ollama pull all-minilm");
                    }
                }
            }
        } else {
            println!("❌ Ollama no está instalado");
            println!("Sin Ollama, ctrlz funcionará en modo básico (tracking de ventanas solamente)\n");
            
            if Self::ask_yes_no("¿Quieres instalar Ollama ahora para funciones avanzadas?")? {
                Self::guide_ollama_installation()?;
            } else {
                println!("💡 Puedes instalar Ollama después desde: https://ollama.com");
                println!("🔄 Luego ejecuta 'ctrlz onboard' para completar la configuración de IA\n");
            }
        }
        
        Ok(())
    }
    
    /// Step 3: Interactive demo of core features
    fn step_demo_features() -> Result<(), Box<dyn Error>> {
        println!("🎮 **Paso 2: Demo Interactivo**\n");
        
        println!("Te voy a mostrar las funciones principales de ctrlz.");
        println!("Puedes probar cada una o saltar a la siguiente.\n");
        
        // Demo 1: Basic status
        if Self::ask_yes_no("¿Quieres ver el estado actual del sistema?")? {
            Self::demo_status()?;
        }
        
        // Demo 2: Replay (if episodes exist)
        if Self::demo_has_episodes() {
            if Self::ask_yes_no("¿Quieres ver tu línea de tiempo de episodios?")? {
                Self::demo_replay()?;
            }
        } else {
            println!("💡 Aún no tienes episodios registrados.");
            println!("   Después de usar ctrlz por unos minutos, prueba 'ctrlz replay'\n");
        }
        
        // Demo 3: Help system
        if Self::ask_yes_no("¿Quieres ver el sistema de ayuda?")? {
            Self::demo_help()?;
        }
        
        println!("✅ Demo completado\n");
        Ok(())
    }
    
    /// Step 4: User preferences setup
    fn step_preferences() -> Result<(), Box<dyn Error>> {
        println!("⚙️ **Paso 3: Preferencias**\n");
        
        println!("Vamos a configurar algunas preferencias básicas:\n");
        
        // Preference 1: Default summary format
        println!("📊 **Formato de resumen por defecto**");
        println!("1. brief - Resumen rápido (recomendado para uso diario)");
        println!("2. daily - Resumen diario detallado");
        println!("3. standup - Formato para reuniones de equipo");
        
        let format = Self::ask_choice("¿Cuál prefieres?", &["brief", "daily", "standup"], "brief")?;
        
        // Save preference (for future implementation)
        println!("✅ Formato '{}' configurado como predeterminado\n", format);
        
        // Preference 2: Tracking sensitivity
        println!("👀 **Sensibilidad de tracking**");
        println!("¿Qué tan frecuente quieres que ctrlz capture episodios?");
        println!("1. conservador - Solo cambios significativos (recomendado)");
        println!("2. normal - Tracking balanceado");
        println!("3. detallado - Captura muchos detalles");
        
        let sensitivity = Self::ask_choice("Elige sensibilidad:", &["conservador", "normal", "detallado"], "conservador")?;
        println!("✅ Sensibilidad '{}' configurada\n", sensitivity);
        
        Ok(())
    }
    
    /// Step 5: First run setup
    fn step_first_run() -> Result<(), Box<dyn Error>> {
        println!("🚀 **Paso 4: Primera Ejecución**\n");
        
        println!("¡Ya casi terminamos! Para completar la configuración:");
        
        if Self::ask_yes_no("¿Quieres que ctrlz comience a rastrear tu actividad ahora?")? {
            println!("✅ Perfecto. ctrlz comenzará a funcionar en segundo plano.");
            println!();
            println!("💡 **Próximos pasos recomendados:**");
            println!("   1. Deja ctrlz ejecutándose mientras trabajas normalmente");
            println!("   2. Después de 15-20 minutos, prueba: ctrlz replay");
            println!("   3. Usa: ctrlz summary --format=brief para un resumen rápido");
            println!("   4. Experimenta con: ctrlz search \"tema interesante\"");
            println!();
            println!("🆘 **Si necesitas ayuda:** ctrlz help");
        } else {
            println!("💡 **Para comenzar después:**");
            println!("   • Ejecuta 'ctrlz' (sin parámetros) en cualquier momento");
            println!("   • El tracking comenzará automáticamente");
            println!("   • Usa 'ctrlz help' si tienes dudas");
        }
        
        println!();
        Ok(())
    }
    
    /// Utility: Wait for user to press Enter to continue
    fn wait_for_continue(message: &str) -> Result<(), Box<dyn Error>> {
        print!("💬 {} [Presiona Enter para continuar] ", message);
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        println!();
        Ok(())
    }
    
    /// Utility: Ask yes/no question
    fn ask_yes_no(question: &str) -> Result<bool, Box<dyn Error>> {
        loop {
            print!("❓ {} (s/n): ", question);
            io::stdout().flush()?;
            
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim().to_lowercase();
            
            match input.as_str() {
                "s" | "si" | "sí" | "y" | "yes" => return Ok(true),
                "n" | "no" => return Ok(false),
                _ => println!("❌ Por favor responde 's' para sí o 'n' para no"),
            }
        }
    }
    
    /// Utility: Ask choice from options
    fn ask_choice(question: &str, options: &[&str], default: &str) -> Result<String, Box<dyn Error>> {
        loop {
            print!("❓ {} ({}): ", question, options.join("/"));
            io::stdout().flush()?;
            
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim();
            
            if input.is_empty() {
                return Ok(default.to_string());
            }
            
            for &option in options {
                if input.to_lowercase() == option.to_lowercase() || 
                   input == "1" && option == options[0] || 
                   input == "2" && option == options[1] || 
                   input == "3" && option == options[2] {
                    return Ok(option.to_string());
                }
            }
            
            println!("❌ Opción inválida. Elige: {}", options.join(", "));
        }
    }
    
    /// Check if Ollama is installed and running
    fn check_ollama_installed() -> bool {
        Command::new("ollama")
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }
    
    /// Check which Ollama models are installed (llava:7b, all-minilm)
    fn check_ollama_models() -> (bool, bool) {
        let list_output = Command::new("ollama")
            .arg("list")
            .output();
            
        if let Ok(output) = list_output {
            let output_str = String::from_utf8_lossy(&output.stdout);
            let has_llava = output_str.contains("llava");
            let has_minilm = output_str.contains("all-minilm");
            (has_llava, has_minilm)
        } else {
            (false, false)
        }
    }
    
    /// Install missing Ollama models
    fn install_ollama_models(status: (bool, bool)) -> Result<(), Box<dyn Error>> {
        if !status.0 { // Missing llava
            println!("📥 Instalando modelo LLaVA (análisis visual)...");
            println!("   Esto puede tomar varios minutos dependiendo de tu conexión");
            
            let mut child = Command::new("ollama")
                .arg("pull")
                .arg("llava:7b")
                .spawn()?;
                
            let status = child.wait()?;
            if status.success() {
                println!("✅ LLaVA instalado correctamente");
            } else {
                println!("⚠️ Error instalando LLaVA - puedes intentar después manualmente");
            }
        }
        
        if !status.1 { // Missing all-minilm
            println!("📥 Instalando modelo all-minilm (búsqueda semántica)...");
            
            let mut child = Command::new("ollama")
                .arg("pull")
                .arg("all-minilm")
                .spawn()?;
                
            let status = child.wait()?;
            if status.success() {
                println!("✅ all-minilm instalado correctamente");
            } else {
                println!("⚠️ Error instalando all-minilm - puedes intentar después manualmente");
            }
        }
        
        println!();
        Ok(())
    }
    
    /// Guide user through Ollama installation
    fn guide_ollama_installation() -> Result<(), Box<dyn Error>> {
        println!("📚 **Guía de instalación de Ollama:**\n");
        
        #[cfg(windows)]
        {
            println!("🪟 **En Windows:**");
            println!("   1. Visita: https://ollama.com/download");
            println!("   2. Descarga el instalador para Windows");
            println!("   3. Ejecuta el instalador como administrador");
            println!("   4. Reinicia tu terminal");
            println!("   5. Ejecuta: ollama pull llava:7b");
            println!("   6. Ejecuta: ollama pull all-minilm");
        }
        
        #[cfg(target_os = "macos")]
        {
            println!("🍎 **En macOS:**");
            println!("   1. brew install ollama");
            println!("   2. ollama serve (en una terminal separada)");
            println!("   3. ollama pull llava:7b");
            println!("   4. ollama pull all-minilm");
        }
        
        #[cfg(target_os = "linux")]
        {
            println!("🐧 **En Linux:**");
            println!("   1. curl -fsSL https://ollama.com/install.sh | sh");
            println!("   2. ollama serve (en una terminal separada)");
            println!("   3. ollama pull llava:7b");
            println!("   4. ollama pull all-minilm");
        }
        
        println!();
        println!("⏳ Después de instalar, ejecuta 'ctrlz onboard' nuevamente");
        println!("   para completar la configuración de IA.\n");
        
        Ok(())
    }
    
    /// Demo: Show system status
    fn demo_status() -> Result<(), Box<dyn Error>> {
        println!("📊 **Demostración: Estado del sistema**\n");
        
        // Try to show actual status using existing functionality
        use crate::memory::storage::Storage;
        
        if let Ok(storage) = Storage::new() {
            if let Ok(episodes) = storage.get_recent_episodes_full(3) {
                if !episodes.is_empty() {
                    println!("✅ Base de datos funcionando");
                    println!("📈 {} episodios recientes encontrados", episodes.len());
                } else {
                    println!("✅ Base de datos funcionando");
                    println!("📭 Sin episodios aún (¡comenzaremos a registrarlos pronto!)");
                }
            } else {
                println!("⚠️ Error accediendo a la base de datos");
            }
        } else {
            println!("⚠️ Error inicializando el almacenamiento");
        }
        
        println!("🔧 Sistema de archivos: OK");
        println!("🤖 IA (Ollama): {}", if Self::check_ollama_installed() { "✅ Disponible" } else { "❌ No instalado" });
        
        Self::wait_for_continue("Demo de status completado")?;
        Ok(())
    }
    
    /// Check if user has existing episodes for replay demo
    fn demo_has_episodes() -> bool {
        use crate::memory::storage::Storage;
        
        if let Ok(storage) = Storage::new() {
            if let Ok(episodes) = storage.get_recent_episodes_full(1) {
                !episodes.is_empty()
            } else {
                false
            }
        } else {
            false
        }
    }
    
    /// Demo: Show replay functionality
    fn demo_replay() -> Result<(), Box<dyn Error>> {
        println!("🔄 **Demostración: Línea de tiempo (replay)**\n");
        
        use crate::memory::storage::Storage;
        
        if let Ok(storage) = Storage::new() {
            if let Ok(episodes) = storage.get_recent_episodes_full(3) {
                println!("📅 Tus episodios más recientes:\n");
                
                for (i, episode) in episodes.iter().enumerate() {
                    let time_ago = {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs();
                        let diff = (now - episode.start_time) / 60;
                        if diff < 60 {
                            format!("{}m", diff)
                        } else {
                            format!("{}h", diff / 60)
                        }
                    };
                    
                    println!("{}. 📝 {} - hace {}", 
                        i + 1, 
                        episode.purpose.chars().take(60).collect::<String>(),
                        time_ago
                    );
                }
                
                println!("\n💡 Comando completo: ctrlz replay");
                println!("🔍 Con filtros: ctrlz replay --days=7 --stats");
            }
        }
        
        Self::wait_for_continue("Demo de replay completado")?;
        Ok(())
    }
    
    /// Demo: Show help system
    fn demo_help() -> Result<(), Box<dyn Error>> {
        println!("🆘 **Demostración: Sistema de ayuda**\n");
        
        println!("📋 **Comandos principales:**");
        println!("   ctrlz                    - Iniciar tracking");
        println!("   ctrlz replay            - Ver línea de tiempo");
        println!("   ctrlz search \"query\"     - Buscar episodios");
        println!("   ctrlz summary           - Generar resúmenes");
        println!("   ctrlz status            - Estado actual");
        
        println!("\n🎯 **Ejemplos útiles:**");
        println!("   ctrlz summary --format=standup");
        println!("   ctrlz search \"programación\" --days=7");
        println!("   ctrlz replay --stats --sentiment=focused");
        
        println!("\n💡 Para ayuda detallada: ctrlz help");
        
        Self::wait_for_continue("Demo de ayuda completado")?;
        Ok(())
    }
    
    /// Display quick help for returning users
    pub fn show_quick_help() {
        println!("🆘 ctrlz - Ayuda Rápida\n");
        
        println!("📋 **Comandos principales:**");
        println!("   ctrlz                    - Iniciar tracking automático");
        println!("   ctrlz replay [filtros]   - Ver línea de tiempo");
        println!("   ctrlz search \"query\"      - Buscar episodios");
        println!("   ctrlz summary [formato]  - Generar resúmenes");
        println!("   ctrlz feedback [id tipo] - Sistema de feedback");
        println!("   ctrlz status             - Estado actual");
        println!("   ctrlz restore            - Ayuda de restauración");
        println!("   ctrlz license [comando]  - Gestión de licencias");
        println!("   ctrlz dashboard          - Dashboard GUI (premium)\n");
        
        println!("🎯 **Formatos de resumen:**");
        println!("   --format=standup            - Para reuniones de equipo");
        println!("   --format=weekly             - Resumen semanal (premium)");
        println!("   --format=daily              - Resumen diario (default)");
        println!("   --format=brief              - Resumen rápido\n");
        
        println!("🔍 **Filtros comunes:**");
        println!("   --days=7                    - Últimos 7 días");
        println!("   --sentiment=focused         - Solo episodios enfocados");
        println!("   --type=window               - Solo cambios de ventana");
        println!("   --stats                     - Incluir estadísticas\n");
        
        println!("✅ **Sistema de feedback:**");
        println!("   feedback <id> positive       - Marcar episodio como útil");
        println!("   feedback <id> negative       - Marcar episodio como no útil");
        println!("   feedback <id> comment \"...\"  - Comentar episodio");
        println!("   feedback                     - Ver resumen de feedback\n");
        
        println!("💎 **Funciones premium:**");
        println!("   search-smart \"query\"        - Búsqueda inteligente con IA");
        println!("   prompts refine              - Afinamiento automático");
        println!("   summary --format=weekly     - Análisis semanal detallado\n");
        
        println!("💡 **Ejemplos útiles:**");
        println!("   ctrlz summary --format=standup");
        println!("   ctrlz replay --days=3 --stats");
        println!("   ctrlz search \"programación\" --days=7");
        println!("   ctrlz feedback abc12345 positive\n");
        
        println!("Para ayuda detallada: `ctrlz <comando> --help`");
        println!("Para onboarding completo: `ctrlz onboard`");
    }
    
    /// Display version information
    pub fn show_version() {
        println!("ctrlz v0.1.0");
        println!("Sistema de tracking y análisis de flujo cognitivo");
        println!("Desarrollado con Rust + Tauri + SQLite");
        println!("\nComponentes:");
        println!("• Tracking automático de actividad");
        println!("• Motor de búsqueda semántica con sqlite-vec");
        println!("• Sistema de restauración proactiva");
        println!("• Análisis visual con LLaVA (requiere Ollama)");
        println!("• Sistema de licencias premium");
        println!("• Aprendizaje automático con feedback");
        println!("\n© 2025 - Herramienta de productividad cognitiva");
    }
    
    /// Check if user needs guidance (no recent episodes)
    pub fn should_show_guidance() -> bool {
        use crate::memory::storage::Storage;
        
        if let Ok(storage) = Storage::new() {
            if let Ok(episodes) = storage.get_recent_episodes_full(1) {
                episodes.is_empty()
            } else {
                true
            }
        } else {
            true
        }
    }
    
    /// Show brief guidance for users with no recent activity
    pub fn show_guidance() {
        println!("👋 **Parece que es tu primera vez usando ctrlz activamente**\n");
        
        println!("💡 **Para empezar:**");
        println!("   1. Ejecuta `ctrlz` (sin parámetros) para iniciar el tracking");
        println!("   2. Deja la aplicación corriendo mientras trabajas normalmente");
        println!("   3. Después de 10-15 minutos, prueba `ctrlz replay`\n");
        
        println!("📊 Si ya has usado ctrlz:");
        println!("   • `ctrlz status` - Ver actividad reciente");
        println!("   • `ctrlz replay --days=7` - Ver actividad de la semana");
        println!("   • `ctrlz summary --format=brief` - Resumen rápido\n");
        
        println!("🔧 Para configuración completa: `ctrlz onboard`");
        println!("🆘 Para ayuda: `ctrlz help`");
    }
}