# Versionado y Compatibilidad

> **Estado:** Vigente.
> NB Books declara que se diseña para durar diez años. Esa promesa se cumple o se incumple aquí.

El proyecto mantiene **cinco contratos versionados de forma independiente**. Confundirlos es la causa habitual de
roturas silenciosas.

| Contrato | Consumidor | Regla |
|---|---|---|
| Versión de la aplicación | Usuario final | SemVer |
| Esquema de base de datos | La instalación del propio usuario | Entero incremental, solo hacia adelante |
| Contrato IPC | El frontend de la misma versión | Puede cambiar entre versiones; se distribuye acoplado |
| Formato de exportación e intercambio | Usuario y otras herramientas | SemVer; compatibilidad hacia atrás prioritaria. Versión 1, especificado en [api/export-format.md](api/export-format.md) |

---

## 1. Esquema de base de datos

* Versión entera incremental. Cada migración sube exactamente un número.
* Solo hacia adelante. No hay scripts de reversión (ver
  [migrations.md](migrations.md)).
* Una versión antigua de la aplicación que encuentra una base de datos más nueva **debe negarse a operar** y
  explicarlo, en lugar de intentar leerla.
* Antes de una migración no trivial se crea una copia de seguridad automática.

### Reglas de evolución de tablas
* Añadir columnas con valor por defecto: permitido.
* Renombrar columnas en sitio: prohibido. Se añade la nueva, se migran los datos y la antigua se marca obsoleta.
* Eliminar columnas: solo tras al menos una versión menor de deprecación registrada.

---

## 3. Eventos del Event Bus

Los eventos son un contrato entre servicios y con el frontend.

* Los payloads solo pueden crecer con campos opcionales.
* Renombrar un evento o cambiar el tipo de un campo requiere un evento nuevo y un periodo de convivencia.
* Cada evento declara su versión de esquema; los consumidores deben ignorar campos desconocidos.

---

## 4. Formato de exportación

Es el contrato más importante para la longevidad, porque es lo que permite al usuario irse.

* Formato abierto, documentado y legible sin NB Books.
* Debe incluir documentos referenciados o sus hashes, metadatos, colecciones, anotaciones con sus locators,
  progreso y preferencias.
* La importación debe aceptar todas las versiones anteriores del formato. Romper esto equivale a destruir los
  respaldos de los usuarios.

---

## 5. Política de deprecación

1. Se anuncia en las notas de release, con motivo y alternativa.
2. Se mantiene funcionando durante al menos una versión menor, emitiendo advertencia.
3. Se elimina en una versión mayor.

Ninguna función que el usuario esté usando desaparece sin aviso previo ni sin ruta de migración. Esto es la
aplicación directa del principio "evolucionar sin romper".
