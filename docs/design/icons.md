# Catálogo de Iconos

> **Estado:** Vigente. La fuente es `src/lib/ui/iconos.ts`; una prueba comprueba que este
> documento y el código no divergen.

**En NB Books no hay emojis.** Todo lo que parece un icono es un icono: trazo dibujado que hereda el color del
tema. El motivo está en [ui-conventions.md](ui-conventions.md), sección 1.

## El lenguaje visual

Quien sustituya estos trazos por otros dibujos tiene que respetar seis cosas. Son las que hacen que la barra no
parezca un collage:

| Propiedad | Valor |
|---|---|
| Rejilla | 24 por 24, `viewBox="0 0 24 24"` |
| Área segura | 20 por 20: nada se dibuja fuera de `2..22` |
| Grosor del trazo | 1,5, constante |
| Extremos y uniones | Redondeados |
| Relleno | Ninguno |
| Color | `currentColor`, nunca propio |

Un icono con relleno o con color propio deja de cambiar con el tema, y en alto contraste se queda como estaba.
Uno que se sale del área segura se ve más grande que sus vecinos y nadie sabe por qué; `iconos.test.ts` lo
comprueba sobre cada círculo, cada rectángulo y cada coordenada.

### Las medidas compartidas, que es de donde sale la coherencia

No basta con que cada icono esté bien dibujado: las familias tienen que medir lo mismo. Estas son las que usa el
catálogo, y las que hay que respetar al sustituir un trazo:

| Familia | Medida |
|---|---|
| Círculos de estado y de contenedor | `r = 8.5` centrados en `12,12` |
| Contenedores rectangulares | De `3.5` a `20.5`, con `rx = 2` |
| Renglones de texto | `x` de 7,5 a 16,5, separados 4,5 |
| Chevrones | 6,5 de recorrido |
| Flechas rectas | 15 de fuste |

## La lista completa

Ciento veinticuatro iconos alineados con el catálogo unificado de la suite NB Digital. Ninguno más, y ninguno menos: un
icono que no esté aquí obliga a decidir antes qué significa, y uno que sobra es un dibujo que nadie sabe dónde va.

**Dónde no se repiten, y por qué importa.** Varios conceptos son vecinos y se distinguen a propósito: `lista`
lleva viñetas y `indice`, sangría; `apariencia` parte el círculo por la mitad y `degradado` lo cruza con una
línea; `autor` es una silueta y `cuenta`, la misma silueta dentro de un círculo; `red` son tres arcos de señal y
`sinConexion`, los mismos tachados; `inmersion` es un marco con una sola línea dentro —solo el texto— y
`pantallaCompleta`, las cuatro esquinas de la ventana. Dos iconos que se parecen no son un problema de dibujo:
son dos significados que el usuario va a confundir.

### Destinos de la navegación primaria

| Nombre | Qué representa |
|---|---|
| `inicio` | La pantalla de arranque |
| `biblioteca` | Todo lo que el usuario tiene |
| `lector` | El documento abierto |
| `estudio` | Notas, anotaciones y vocabulario |
| `auriculares` | Escuchar audiolibros |
| `ajustes` | Preferencias |
| `descubrir` | Exploración y recomendaciones |

### Carcasa

| Nombre | Qué representa |
|---|---|
| `menu` | Plegar y desplegar la barra lateral |
| `buscar` | Búsqueda |
| `cerrar` | Cerrar un panel, un documento o un diálogo |
| `atras` | Volver |
| `adelante` | Avanzar |
| `retroceder` | Volver unos segundos en el audio |
| `saltar` | Adelantar unos segundos en el audio |
| `luna` | Temporizador de sueño |
| `arriba` | Subir, plegar |
| `abajo` | Bajar, desplegar |
| `izquierda` | Anterior |
| `derecha` | Siguiente |
| `expandir` | Ocupar más |
| `contraer` | Ocupar menos |
| `contraerBarra` | Plegar la barra lateral |
| `expandirBarra` | Desplegar la barra lateral |
| `salirPantallaCompleta` | Salir de pantalla completa |
| `mas` | Añadir |
| `masHorizontal` | Más opciones |
| `comprobado` | Hecho, seleccionado |
| `anclar` | Fijar elemento |
| `externo` | Abrir enlace o recurso externo |
| `sol` | Modo claro y lo de hoy en Estudio |

### Biblioteca

| Nombre | Qué representa |
|---|---|
| `cuadricula` | Vista de portadas |
| `cuadriculaGrande` | Vista de tarjetas grandes |
| `cuadriculaPequena` | Vista compacta de portadas |
| `lista` | Vista de lista |
| `mosaico` | Vista de portadas pequeñas |
| `ordenar` | Criterio de orden, y el sentido de mayor a menor |
| `ordenarAscendente` | El sentido de menor a mayor |
| `filtrar` | Filtro activo |
| `estanteria` | Agrupación por regla |
| `autor` | Persona |
| `artista` | Intérprete o creador |
| `serie` | Secuencia de obras |
| `materia` | Tema o etiqueta |
| `duplicado` | Varias copias del mismo contenido; las tarjetas de estudio |
| `noDisponible` | El archivo no está donde debería |
| `portadaAusente` | La edición no tiene portada |
| `progreso` | Cuánto se lleva leído |
| `importar` | Traer documentos |
| `exportar` | Llevarse datos |
| `descargar` | Descargar recurso |
| `carpeta` | Ubicación en disco |
| `favorito` | Elemento marcado como favorito |
| `porRevisar` | Elementos pendientes de revisión |

### Lector y audio

| Nombre | Qué representa |
|---|---|
| `indice` | Tabla de contenidos |
| `mundo` | Los nombres del libro y con quién se cruza cada uno |
| `anotaciones` | Anotaciones del documento |
| `nota` | Escribir una nota |
| `resaltar` | Resaltar la selección |
| `marcador` | Marcar la posición |
| `subrayar` | Subrayar palabras sueltas |
| `trazoLibre` | Dibujar a mano alzada sobre la página |
| `tipografia` | Ajustes del plano del libro |
| `modoLectura` | Día, sepia, nocturno y los demás |
| `inmersion` | Retirar la carcasa |
| `pantallaCompleta` | Pantalla completa del sistema |
| `vistaDividida` | Dos documentos a la vez |
| `cambiarMitad` | Pasar el foco a la otra mitad |
| `extenderArriba` | Extender la selección hacia arriba |
| `extenderAbajo` | Extender la selección hacia abajo |
| `diccionario` | Consulta sobre la selección |
| `voz` | Lectura en voz alta |
| `microfono` | Captura o entrada de voz |
| `reproducir` | Empezar |
| `pausa` | Detener |
| `anterior` | Fragmento o pista anterior |
| `siguiente` | Fragmento o pista siguiente |
| `aleatorio` | Orden aleatorio |
| `repetir` | Repetir secuencia |
| `repetirUna` | Repetir elemento actual |
| `volumen` | Nivel de audio |
| `silencio` | Audio silenciado |
| `fondoSonoro` | Paisaje sonoro de lectura |
| `reloj` | Temporizador o tiempo restante |
| `cola` | Cola de reproducción o lectura |
| `album` | Colección o álbum de audio |
| `cancion` | Pista individual de audio |
| `playlists` | Listas guardadas |
| `letras` | Transcripción o texto sincronizado |
| `ecualizador` | Ajuste de frecuencias |
| `dj` | Mezcla asistida |
| `minirreproductor` | Ventana compacta de reproducción |
| `aCiegas` | Escucha sin revelar título |
| `tuMusica` | Perfil personal de escucha |

### Estudio

| Nombre | Qué representa |
|---|---|
| `vocabulario` | Palabras consultadas |
| `metas` | Objetivos del usuario |
| `plan` | Plan de lectura |
| `tablero` | Tablero de notas por columnas |
| `enlace` | Enlace entre notas |
| `retroenlace` | Quién apunta aquí |

### Estado

| Nombre | Qué representa |
|---|---|
| `correcto` | Todo bien |
| `advertencia` | Algo que conviene saber |
| `error` | Algo que ha fallado |
| `informacion` | Contexto adicional |
| `sinConexion` | Sin red, o red desactivada |
| `degradado` | Un componente funciona a medias |
| `cargando` | En curso |

### Acciones

| Nombre | Qué representa |
|---|---|
| `editar` | Modificar |
| `borrar` | Dar de baja |
| `copiar` | Duplicar al portapapeles |
| `reintentar` | Volver a intentarlo |

### Ajustes

| Nombre | Qué representa |
|---|---|
| `apariencia` | Tema y densidad |
| `accesibilidad` | Contraste, movimiento, escala |
| `idioma` | Idioma de la interfaz |
| `almacenamiento` | Dónde vive la biblioteca |
| `red` | Salida a internet |
| `telefono` | Los teléfonos con NB Books Mobile |
| `equipo` | Equipo de escritorio |
| `privacidad` | Consentimiento y registro |
| `candado` | Seguridad y credenciales |
| `qr` | Emparejamiento por código QR |
| `teclado` | Atajos de teclado |
| `extensiones` | Módulos y complementos |
| `ia` | Modelos y proveedores |
| `cuenta` | Identidad y vinculación |

## Cómo se usan

```svelte
<Icon nombre="biblioteca" /> <!-- decorativo, junto a un texto -->
<Icon nombre="cerrar" etiqueta="Cerrar el Panel" /> <!-- solo, con nombre accesible -->
```

Un icono que acompaña a un texto **no se anuncia**: el lector de pantalla ya lee el texto, y oírlo dos veces es
ruido. Solo el icono que va solo lleva `etiqueta`.

---

## La marca

La marca de la aplicación **no** es un icono del catálogo. `Logo.svelte` muestra el SVG oficial
`static/NB_Books.svg`, copia íntegra de `docs/assets/branding/NB_Books.svg`, sin máscara ni recoloración.
El disco dorado y la silueta marfil conservan los colores originales en todos los temas y lenguajes visuales,
igual que la marca de NB Sound. Los colores literales del activo de marca no son colores de controles.

La marca es estática: no navega, no recibe foco ni se puede arrastrar. Su nombre accesible es NB Books.

| Dónde | Tamaño del activo |
|---|---|
| Barra lateral desplegada | 4,5 rem |
| Riel lateral | 2,75 rem |

### El icono del sistema operativo

Es el mismo dibujo, y no el mismo archivo: el que ve el gestor de ventanas no puede ser una máscara ni heredar
nada, porque fuera de la aplicación no hay tema. Lleva **los colores del propio SVG** —disco
`#FEB61A`, silueta `#FEF9F2`— y no los de `gabinete`: el icono es uno de un juego común a las aplicaciones de
NB Digital, y fuera de la ventana manda ese juego. De ahí salen los tamaños más el `.ico` y el `.icns`:

```bash
rsvg-convert -w 1024 -h 1024 docs/assets/branding/NB_Books.svg -o docs/assets/branding/app-icon.png
pnpm tauri icon docs/assets/branding/app-icon.png
```

El maestro vive en `docs/assets/branding/app-icon.png` y es el SVG trazado sin retocar. La interfaz conserva
también los colores oficiales del SVG.

### El icono de la pestaña

Es la misma composición, a 128 px, en `static/favicon.png`. No es un glifo del catálogo: el sitio donde va un
logotipo lleva el logotipo, no un icono parecido: la marca es una sola en todas partes. Y como la silueta suelta
es casi blanca, aquí tampoco puede ir sin su disco, o desaparece en una pestaña clara.

Sin este archivo, todo navegador pide `/favicon.ico` y recibe un 404 en cada carga, que es exactamente el tipo de
error de consola que `e2e/flujo.spec.ts` prohíbe en su `afterEach`.
