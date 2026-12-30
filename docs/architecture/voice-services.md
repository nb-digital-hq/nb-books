# Servicios de Voz: qué hay, qué dan gratis y qué protocolo hablan

> **Estado:** Vigente. Compara los servicios de síntesis de voz que la aplicación puede usar como "voz de un
> servicio", con cifras tomadas de la documentación de cada uno (consultadas el 2026-09-02), y fija el contrato del
> proveedor. La voz del sistema y la neuronal local están en [ai/local-models.md](ai/local-models.md), sección 7.

## 1. La unidad que hace comparables las ofertas

Las capas gratuitas se anuncian en unidades distintas —caracteres al mes, minutos de audio, créditos, "neuronas"—
y ninguna dice lo único que importa aquí: **cuántos libros se pueden escuchar**.

La conversión que se usa en todo el documento:

* Un libro de tamaño medio son **unos 400.000 caracteres**.
* Narrado a ritmo normal (~150 palabras por minuto, ~6 caracteres por palabra en español) son
  **unas 7,5 horas de audio**.

Con eso, una oferta de "10.000 caracteres al mes" deja de sonar a algo y pasa a ser lo que es: **once minutos de
narración al mes**, o el 2,5 % de un libro.

## 2. La tabla

Ordenada por lo que de verdad rinde. "Permanente" significa que se renueva mientras la cuenta exista, frente a
una prueba que caduca.

| Servicio | Capa gratuita | Permanente | Tarjeta | Español | Protocolo | Libros al mes |
|---|---|---|---|---|---|---|
| **Cloudflare Workers AI**, MeloTTS | 10.000 neuronas/día; MeloTTS cuesta 18,2 por minuto de audio | Sí | **No** | Sin confirmar (ver §4) | Propio | **~37** (9,2 h/día) |
| **Google Cloud TTS** | 1.000.000 car./mes | Sí | Sí | Sí | Propio (JSON, audio en base64) | ~2,5 |
| **Azure Speech** | 500.000 car./mes (neuronal) | Sí | Sí | Sí | Propio (REST + SSML) | ~1,25 |
| **Unreal Speech** | 250.000 car./mes (6 h) | Sin declarar | No | Sí (8 idiomas) | Propio | ~0,6 |
| **Cloudflare**, Deepgram `aura-2-es` | 10.000 neuronas/día; cuesta 2.727 por 1.000 car. | Sí | No | Sí | Propio | ~0,27 (3.667 car./día) |
| **Groq**, PlayAI Dialog | Límites de la capa gratuita general | Sí | No | **No**: inglés y árabe | **`/v1/audio/speech`** | Según el idioma (§5) |
| **ElevenLabs** | 10.000 car./mes | Sí | No | Sí | Propio | ~0,025 (11 min/mes) |
| **Amazon Polly** | 5.000.000 car./mes | **No**: 12 meses | Sí | Sí | AWS SigV4 | — |
| **Lemonfox** | Prueba de 1 mes | **No** | — | Sí | `/v1/audio/speech` | — |
| **DeepInfra** | 1 USD de crédito | **No** | — | — | `/v1/audio/speech` | — |

## 3. Las tres conclusiones que cambian el diseño

1. **El protocolo compatible con OpenAI (`/v1/audio/speech`) solo lo habla de forma gratuita y permanente Groq, que
   no hace español.** Su valor real es que lo hablan también los servidores de síntesis que se levantan en la propia
   máquina o en la red propia.
2. **Todos los servicios remotos piden credencial**, y por eso la credencial vive en el llavero del sistema
   ([authentication.md](security/authentication.md)).
3. **Las ofertas que suenan generosas no lo son, y la que menos lo parece es la mejor.** ElevenLabs da once
   minutos al mes. Cloudflare cobra MeloTTS **por minuto de audio y no por carácter**, y esa diferencia de
   unidad es la que lo convierte en el único con holgura para escuchar libros enteros: sale treinta y siete
   veces más que Google, con una cuenta gratuita y sin tarjeta.

## 4. Lo que no está confirmado, dicho como tal

**El español de MeloTTS en Cloudflare.** El esquema del modelo declara `lang` como cadena libre, con `en` y `fr`
de ejemplo y sin lista de valores válidos. Hay un
[informe abierto contra la documentación de Cloudflare](https://github.com/cloudflare/cloudflare-docs/issues/23308)
en el que `lang: "es"` devuelve `8002: Invalid input`, y se cerró sin publicar la lista.

La hipótesis, que **no está comprobada**: MeloTTS nombra sus idiomas en mayúsculas —`EN`, `ES`, `FR`, `ZH`,
`JP`, `KR`— y Cloudflare parece pasar el valor tal cual al modelo, así que quien probó `es` habría fallado por
la caja de la cadena y no por falta de soporte. La primera prueba real contra el servicio tiene que ser esa, y
hasta que se haga, la fila de la tabla se queda como está: sin confirmar.

## 5. Por qué un servicio que no hace español sigue sirviendo

Porque el idioma que importa no es el de quien lee: es el del libro. Un catálogo con libros en inglés se narra
con un servicio de inglés, y descartarlo por no hacer español sería descartarlo por una pregunta que no se le
estaba haciendo.

Eso convierte el idioma en **parte del contrato del proveedor**, no en un detalle de configuración: cada
servicio declara qué idiomas hace, el documento ya sabe en cuál está, y un servicio que no cubre el idioma del
libro **no se ofrece para ese libro**. Sin eso, la alternativa es que alguien encienda Groq, abra una novela en
español y escuche un acento inglés leyendo fonética española, sin ninguna pista de por qué.

## 5.1 Cómo se escribe el servidor, y qué hace la aplicación con lo escrito

Cada guía escribe la dirección a su manera, y quien configura copia la suya. Se admiten todas y llevan al mismo
punto: con o sin `http://`, con o sin `/v1`, con `/v1/audio` o la dirección entera del punto de síntesis, con o
sin barra final y con el esquema o la ruta en mayúsculas. Lo interpreta **el runtime** (`speech::Destino`), y
Ajustes enseña debajo del campo la dirección exacta que resulta, para no descubrirla al fallar.

**Sin esquema, el esquema depende de a dónde apunta.** Suponer siempre `https` haría que escribir `localhost:8880`
intentara hablar cifrado con un servidor local que no lo está. Hacia la propia máquina o la red propia, por dirección
numérica, se supone `http`; hacia fuera, `https`. Quien decide si el resultado puede salir sigue siendo la puerta
de red, que no admite el claro hacia internet.

## 5.2 Atribución de voz y modelo en el audio preparado y regeneración

El audio preparado de un capítulo o de un libro almacena en la base de datos (`audio_sections`, V35) la **voz**
(`voice`) y la **revisión de modelo** (`model_rev`) con que se sintetizó.

Cuando se consulta lo preparado de un alcance:
1. El runtime comprueba si la preparación disponible en disco coincide con la voz configurada actualmente y la
   revisión del sintetizador (`matches_current`).
2. Las vistas (`AudiolibrosPanel`, `AudioPanel`) muestran de forma explícita qué voz y revisión de modelo tiene el audio.
3. Si la voz o el modelo difieren de la elección actual, la interfaz lo señala y **ofrece regenerarlo con la voz
   actual**, sin hacerlo de manera automática. La síntesis consume tiempo y cómputo considerables; sobreescribir audio
   existente sin consentimiento explícito violaría el principio de control del usuario sobre sus recursos.
4. Por ser almacenamiento derivado, el audio preparado **no viaja al exportar la biblioteca**.
5. Al quitar un libro se borra también su audio (`Preparador::quitar_de`). Las filas caen en cascada, pero el archivo no:
   por eso al arrancar se repasa la carpeta y se borra el de libros que ya no están, salvo con la biblioteca vacía.

**Compatible se conserva; incompatible se borra solo y se avisa.** Lo preparado con otra voz o con otra revisión del
modelo es compatible: el audio sigue sonando y sus marcas apuntan al texto, así que se conserva y se ofrece
regenerar (punto 3). Lo preparado con una voz que el catálogo ya no tiene -una actualización la retiró- no se puede
regenerar igual ni continuar: al arrancar se borra con su archivo
(`Preparador::retirar_de_voces_retiradas`), y la interfaz lo dice una vez con cuántas preparaciones se fueron.

## 5.3 Frases y escucha: el audiolibro que se sigue

**El `<title>` de cada archivo no se dice.** No se ve en la página, pero está en el texto que sirve de coordenadas a
notas y posiciones, y ahí se queda: la narración empieza donde empieza el `<body>`.

**Se sintetiza frase a frase.** Cada fragmento (`narration_chunks`, con los párrafos del documento) se parte en
frases (`voice/frases.rs`) y de cada una se mide cuándo empieza y cuándo acaba dentro del audio. Se guardan en
`audio_lines` (V49) en la misma transacción que el audio, sin huecos: la suma de las frases es la duración. Las
marcas por fragmento de `audio_marks` siguen siendo las que llevan `Locator`. Cancelar se comprueba entre frases.

Nunca se estima el tiempo de una frase: o se midió, o no se ilumina. Lo preparado antes de la V49 no tiene frases;
se escucha igual y se ofrece prepararlo de nuevo.

**Por dónde se va** se guarda en `audio_listening`, una fila por edición y alcance, con el `Locator` de la frase
que suena además del milisegundo. Una marca puede haber empezado minuto y medio antes, así que `audiobook_lines` da
de cada frase su carácter y con él y su texto se sitúa: es lo que abren «Leer desde aquí» en el PC y «Leer aquí» en
el teléfono. Lo que no tiene frases o no se cuenta en caracteres usa la marca. Si se vuelve a preparar con otra voz el milisegundo ya no vale: se reanuda por el `Locator`
(ADR-004). Es independiente de la posición de lectura. Cuenta como terminado al llegar a los últimos quince
segundos -o al último 5 % en los cortos-, y abrirlo de nuevo empieza desde el principio.

**Los capítulos** salen del índice del documento, situados en la marca que los contiene, y se guardan al preparar
en `audio_chapters` (V49): están aunque el documento no se pueda abrir, y también en el teléfono. Dos entradas que
caen en el mismo instante se quedan en la más concreta. Lo preparado antes de la V49 los recibe al abrirlo.

| Comando | Qué hace |
|---|---|
| `audiobooks(limit, offset)` | La estantería, con la ficha de sus libros; primero lo que se escucha |
| `audiobook(sectionId)` | Archivo, marcas, capítulos y posición |
| `audiobook_lines(sectionId, atMs, limit)` | Una ventana de frases alrededor de un instante |
| `save_listening(sectionId, positionMs)` | Apunta la posición; la interfaz lo llama cada diez segundos y al pausar |

**El temporizador de sueño** baja la voz durante los últimos doce segundos antes de pausar.

## 5.4 El narrador en pantalla

Un adorno de la voz (`src/lib/ui/narrador/`), nunca un control: es `aria-hidden`, no recibe el foco y lo que dice su
globo ya está en el libro. Se carga con `import()` la primera vez que hace falta.

| Archivo | Qué hace |
|---|---|
| `aspecto.ts`, `elenco.ts`, `colores.ts` | Lo que se elige y cómo se guarda en `narrator_stage` (JSON; lo que no se reconoce vuelve al valor de partida) |
| `vida.ts` | Qué gesto toca en cada instante. Función pura del tiempo y de lo que suena |
| `globo.ts` | Qué trozo de la frase se ve y cuántas letras |
| `escena.ts`, `sala.ts`, `asiento.ts`, `muneco.ts`, `pixel.ts` | El dibujo, en píxeles y sin dependencias ni imágenes |
| `nitidez.ts` | De la escena a la pantalla: escala entera y contornos alisados, para que en grande no salgan píxeles enormes |
| `arrastre.ts` | Llevarlo a otra esquina con el ratón; con el teclado se elige en sus opciones |
| `Narrador.svelte` | El lienzo y el globo; no sabe de dónde viene la voz |
| `NarradorDelLector.svelte` | Le da la frase: la del narrador en vivo o el texto entre dos marcas de un audio |

**De dónde sale el ritmo.** Con frases medidas (`audio_lines`) o voz que marca palabras se usa ese avance. Si no, se
reparte la frase por lo que se calcula que dura. Es la única estimación de tiempo que hay, y solo mueve el dibujo:
el resaltado del texto sigue la regla de 5.3.

**No gasta en reposo.** Se pinta a 12 fotogramas por segundo mientras suena o se mueve; oculta la ventana no se
pinta, y 46 segundos después de callarse deja de pedir fotogramas. Con movimiento reducido queda quieto.

**No tapa el texto.** A un lado, el lector reserva su sitio en la rejilla de `.nb-lectura`. En una esquina, el texto lo
rodea ([el hueco](reader-contracts.md#el-hueco-de-una-esquina)); una página fija no se recoloca y ahí también se reserva
el lado. Solo «pantalla completa» lo cubre, porque es lo que se pide.

## 5.5 Los locutores

La cuarta forma de leer en voz alta: voces naturales y ligeras que se calculan en el equipo. Son las diecisiete del
catálogo de NB Sound —cinco en español, ocho en inglés y cuatro en portugués—, de unos 60 MB cada una.

| Pieza | Qué hace |
| --- | --- |
| `voice::locutores::catalogo` | Quiénes son, sus archivos con huella y sus licencias ([revisión](../legal/model-reviews.md)) |
| `voice::locutores::{texto,numeros,fonemas,extranjero,ritmo}` | De la frase escrita a los sonidos: siglas, cifras, acento, nombres de otro idioma y enlaces entre palabras. Código propio: no se usa eSpeak NG, que es GPL |
| `voice::locutores::libro` | Lo propio de un libro: abreviaturas, números romanos, iniciales, horas y cuentas que concuerdan («mil doscientas cincuenta personas») |
| `voice::locutores::motor` | Ejecuta la voz, reparte las pausas, iguala el volumen y pasa a 24 kHz |
| `voice::locutores::estilo` | Expresión, pausas y tono: la preferencia `announcer_style` |
| `voice::locutores::Voces` | Junta a los locutores y a la voz neuronal detrás de `Sintetizador`: leer en directo, oír una muestra y preparar un audiolibro no saben cuál habla |
| `src/lib/voz/locutores.ts`, `ui/ajustes/LocutoresDeVoz.svelte` | El proveedor de la interfaz y su pantalla |

* **Cada libro lo lee alguien de su idioma.** Se elige un locutor por idioma (`announcer_voices`). Sin elección, uno
  del mismo país, uno del mismo idioma y, en último caso, el primero instalado. La regla es la misma en
  `Locutores::para` y en `eleccion.ts`, y se aplica por libro: una colección puede tenerlos en varios idiomas.
* **Lo que ya bajó NB Sound no se baja otra vez.** Con la carpeta de modelos de la suite, una voz entera en la de
  NB Sound se usa desde allí, solo leyéndola. Desde NB Books no se puede quitar.
* **Toda voz se puede oír en Ajustes, y elegir suena.** Vale para los cuatro orígenes: `MuestraDeVoz` hace sonar una
  cada vez y calla lo que estuviera leyendo. Un cambio en «Cómo leen» se oye cuando su preferencia ya está guardada,
  porque el estilo lo lee el runtime. La prueba de velocidad va aparte y al final, porque mide y no suena.
* **Se oyen antes de descargar**: `static/muestras/` lleva una grabación de cada locutor y de
  cada voz de Kokoro, hecha con este mismo motor. La de Kokoro se usa también instalada: generarla tardaba segundos.
* **Una palabra inglesa en un libro en español o portugués** se dice con los sonidos de ese idioma. La que existe en los
  dos (`ingles.txt` la marca con `*` o `+`) es de aquí salvo que su vecina no lo sea, y la mayúscula decide: «Harry come
  pan» y «Come Together». Al tocar la tabla o la regla hay que medir con libros enteros: «leer» o «invisible» caían
  del lado inglés y ninguna prueba con títulos de canciones lo enseñaba.
* Se carga uno a la vez, dentro del tope de memoria de la IA, y se suelta a los pocos minutos sin uso.
* **Con qué escritura se entrenó cada voz importa.** Cuatro de las inglesas usan la genérica y no la de Estados
  Unidos; con la otra decían unas palabras por otras. Lo recoge `Dialecto::EnGenerico`.

`tests/locutores.rs` lee párrafos con las voces instaladas y comprueba que van por delante de lo que duran, que la
velocidad y las pausas se notan y que no hay silencios de más. Necesita `NB_LOCUTORES` con la carpeta de modelos.

## 6. Lo que se descartó, y por qué

* **Los extremos internos de Edge de Microsoft** (`speech.platform.bing.com`), que es lo que usa Readest. No es
  un servicio: es un extremo interno alcanzado por ingeniería inversa, ya con credenciales antiabuso y filtrado
  de rangos de nube. Un puente local como `openai-edge-tts` no cambia el fondo, solo mueve de sitio quién hace
  la petición. Queda como opción que **el usuario puede instalar y apuntar**, no como algo que el producto trae.
* **Las pruebas que caducan** (Lemonfox, DeepInfra, Polly). Una función que deja de existir al mes no es una
  función: es una cuenta atrás.

## 7. Fuentes

* [Cloudflare Workers AI — precios y capa gratuita](https://developers.cloudflare.com/workers-ai/platform/pricing/)
* [Cloudflare Workers AI — MeloTTS](https://developers.cloudflare.com/workers-ai/models/melotts/) y
  [`aura-2-es`](https://developers.cloudflare.com/workers-ai/models/aura-2-es/)
* [Groq — Text to Speech](https://console.groq.com/docs/text-to-speech) y
  [PlayAI Dialog](https://console.groq.com/docs/model/playai-tts)
* [Unreal Speech — API](https://docs.unrealspeech.com/reference/getting-started-with-our-api) y
  [precios](https://unrealspeech.com/pricing)
* [Comparativa de capas gratuitas de TTS](https://freeapihub.com/blog/best-free-text-to-speech-apis)
