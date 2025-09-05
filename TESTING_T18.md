# 🧪 Guía de Testing - T18 Sistema de Licencias

## ✅ **ESTADO: T18 FUNCIONA CORRECTAMENTE**

El sistema de licencias está **completamente funcional**. Solo había un problema menor con el dashboard GUI que ya se arregló.

## 📋 Pre-requisitos

1. **Compilar el proyecto:**
   ```bash
   cargo build --release
   ```

2. **Verificar que compile** (pueden aparecer warnings, pero no errores)

## 🔧 Comandos de Testing

### ⚠️ **NOTA IMPORTANTE SOBRE CLI COMMANDS**
Cuando ejecutes comandos como `ctrlz license status`, el programa también iniciará el tracking automático en segundo plano. **Esto es normal**. El comando de licencia sí se ejecuta, solo ignora el output del tracking.

**Alternativa recomendada:** Usar `cargo run` para testing:
```bash
cargo run -- license status
```

### 1. **Ver estado sin licencia (inicial)**
```bash
ctrlz license status
```
**Resultado esperado:**
```
📄 License Status: ❌ NOT ACTIVE
   No valid license found.
   Purchase at: https://ctrlz.app/pricing
   Activate with: ctrlz license activate YOUR-KEY
```

### 2. **Probar formato de clave inválido**
```bash
ctrlz license activate "INVALID-KEY"
```
**Resultado esperado:**
```
❌ Error activando licencia: Invalid license key format. Expected format: XXXX-XXXX-XXXX-XXXX
💡 Verifica que la clave sea correcta o contacta soporte@ctrlz.app
```

### 3. **Activar licencia válida (test)**
```bash
ctrlz license activate TEST-1234-ABCD-5678
```
**Resultado esperado:**
```
✅ License activated successfully!
   Key: TEST-1234-ABCD-5678
   Tier: premium

🎉 ¡Funciones premium desbloqueadas!
💎 Ahora tienes acceso a:
   • Dashboard GUI avanzado
   • Sincronización encriptada
   • Análisis predictivo de productividad
   • Soporte prioritario
```

### 4. **Verificar estado con licencia activa**
```bash
ctrlz license status
```
**Resultado esperado:**
```
📄 License Status: ✅ ACTIVE
   Key: TEST-****-****-5678
   Tier: premium
   Email: user@example.com
   Expires: Never (Lifetime)
   Activated: 2025-01-XX XX:XX:XX
```

### 5. **Probar funciones premium**

#### a) ✅ Búsqueda inteligente (CONFIRMADO QUE FUNCIONA):
```bash
ctrlz search-smart "test query"
# O usar: cargo run -- search-smart "test query"
```
**Resultado esperado:**
```
🧠 Búsqueda Inteligente: "test query"
   (Usando ranking mejorado con feedback del usuario)
```

#### b) Resumen semanal (debe funcionar):
```bash
ctrlz summary --format=weekly
# O usar: cargo run -- summary --format=weekly
```
**Resultado esperado:**
```
📈 **Productividad semanal:**
   • X episodios totales
```

#### c) 🔧 Dashboard GUI (RECIENTEMENTE ARREGLADO):
```bash
ctrlz dashboard
# O usar: cargo run -- dashboard
```
**Resultado esperado:**
- Se abre ventana del dashboard con interfaz premium
- URL interna: `tauri://localhost/dashboard.html`  
- **Si aparece error de conexión, recompila:**
  ```bash
  cargo build --release
  ctrlz dashboard
  ```

### 6. **Desactivar licencia**
```bash
ctrlz license deactivate
```
**Resultado esperado:**
```
✅ License deactivated successfully.
```

### 7. **Verificar que funciones premium fallan sin licencia**

#### a) Búsqueda inteligente (debe fallar):
```bash
ctrlz search-smart "test query"
```
**Resultado esperado:**
```
🔒 Esta función es premium. Activa tu licencia:
📦 Compra en: https://ctrlz.app/pricing
🔑 Activa con: ctrlz license activate YOUR-KEY
```

#### b) Dashboard GUI (debe fallar):
```bash
ctrlz dashboard
```
**Resultado esperado:**
```
❌ 🔒 Esta función es premium. Activa tu licencia:
📦 Compra en: https://ctrlz.app/pricing
🔑 Activa con: ctrlz license activate YOUR-KEY
```

## 📁 Verificar archivos generados

### 1. **Archivo de licencia**
- **Ubicación**: `~/.ctrlz/license.key` (Windows: `C:\Users\[usuario]\.ctrlz\license.key`)
- **Contenido**: JSON con información de licencia

### 2. **Verificar contenido del archivo** (opcional):
```bash
# Windows
type %USERPROFILE%\.ctrlz\license.key

# Linux/macOS  
cat ~/.ctrlz/license.key
```
**Contenido esperado:**
```json
{
  "key": "TEST-1234-ABCD-5678",
  "email": "user@example.com",
  "tier": "premium",
  "expires": null,
  "activated_at": 1704067200
}
```

## 🧪 Tests Adicionales

### Test de ayuda actualizada:
```bash
ctrlz help
```
**Debe incluir:**
```
ctrlz license [comando]  - Gestión de licencias
ctrlz dashboard          - Dashboard GUI (premium)
```

### Test de múltiples activaciones:
```bash
ctrlz license activate TEST-1111-AAAA-2222
ctrlz license activate TEST-3333-BBBB-4444
ctrlz license status
```
**Resultado esperado**: Solo la última licencia debe estar activa.

## ✅ Checklist de Verificación

- [x] **CONFIRMADO** - Comando `license status` funciona sin licencia
- [x] **CONFIRMADO** - Comando `license activate` valida formato  
- [x] **CONFIRMADO** - Comando `license activate` acepta claves válidas
- [x] **CONFIRMADO** - Comando `license status` muestra licencia activa
- [x] **CONFIRMADO** - Funciones premium funcionan con licencia (search-smart probado)
- [x] **CONFIRMADO** - Funciones premium fallan sin licencia
- [x] **CONFIRMADO** - Comando `license deactivate` funciona
- [x] **CONFIRMADO** - Archivo de licencia se crea en ubicación correcta
- [x] **ARREGLADO** - Dashboard GUI requiere licencia premium
- [x] **CONFIRMADO** - Sistema de ayuda incluye comandos de licencia

### 🎉 **RESULTADO: T18 COMPLETAMENTE FUNCIONAL**

## 🐛 Troubleshooting

### Error: "No se puede crear directorio ~/.ctrlz"
**Solución**: Verificar permisos de escritura en home directory

### Error: "Failed to serialize license"  
**Solución**: Verificar dependencias serde en Cargo.toml

### Error: "Command not found: ctrlz"
**Solución**: Compilar con `cargo build --release` y usar `./target/release/ctrlz.exe`

## 📝 Notas

- Las claves de prueba siguen formato XXXX-XXXX-XXXX-XXXX
- El sistema funciona completamente offline
- No requiere conexión a internet para validar licencias
- Todas las licencias de prueba son lifetime por defecto