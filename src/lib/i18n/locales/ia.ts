/**
 * Los textos de la IA en Ajustes, en los tres idiomas.
 *
 * # Por qué no están en `ajustes` de cada diccionario
 *
 * Porque el diccionario español entra en el paquete de arranque, que tiene un
 * presupuesto de 250 KB (`performance-budgets.md`, sección 4.11), y estos textos
 * solo los usa Ajustes, que se carga al abrirlo. Con los del proveedor externo
 * dentro, el arranque pasaba a 250,4 KB. Aquí viajan con Ajustes: es la misma
 * regla que partió el paquete por destino, aplicada a los textos.
 *
 * El español manda: los otros dos tienen que tener sus mismas claves, y el tipo lo
 * exige. `i18n.test.ts` comprueba además que ninguna esté vacía ni se haya quedado
 * en español.
 */

import type { Idioma } from '../diccionario';

const es = {
  vozOrigen: 'De dónde sale la voz',
  vozOrigenAyuda:
    'Cuatro formas de leer en voz alta. Las tres primeras funcionan en este equipo y no mandan nada fuera.',
  'vozOrigen-local': 'Del sistema',
  'vozOrigen-neural': 'Kokoro',
  'vozOrigen-remote': 'De un servicio',
  'vozOrigen-announcer': 'Locutores',
  'vozOrigenAyuda-local':
    'La que ya trae tu sistema. No hay que descargar nada; cómo suena depende de las voces que tengas instaladas.',
  'vozOrigenAyuda-announcer':
    'Voces naturales en español, inglés y portugués que leen con pausas y entonación, van rápidas en casi cualquier equipo y se ajustan a tu gusto.',
  'vozOrigenAyuda-neural':
    'La voz más natural en español. Pide un equipo potente: si el tuyo no la lleva en directo, prepara antes el capítulo.',
  'vozOrigenAyuda-remote':
    'La de un servicio que configuras tú. El texto de cada párrafo sale de este equipo hacia donde digas.',
  locutoresAyuda:
    'Cada libro lo lee quien elijas para su idioma. Óyelos antes de descargar: las muestras ya vienen incluidas.',
  locutoresSinMotor:
    'Esta instalación no trae el motor de los locutores, así que aquí no se pueden usar.',
  locutorLee: 'Lee',
  locutorNinguno: 'Ninguno descargado',
  locutorMujer: 'Mujer',
  locutorHombre: 'Hombre',
  locutorOir: 'Oír a',
  locutorCallar: 'Callar a',
  locutorUsar: 'Que lea',
  locutorElegido: 'Lee tus libros',
  locutorComoLeen: 'Cómo leen',
  locutorComoLeenAyuda:
    'Vale para todos los locutores. Al cambiarlo suena enseguida, para que oigas cómo queda.',
  locutorExpresion: 'Expresión',
  'locutorExpresion-serena': 'Serena',
  'locutorExpresion-natural': 'Natural',
  'locutorExpresion-viva': 'Viva',
  locutorPausas: 'Pausas',
  'locutorPausas-cortas': 'Cortas',
  'locutorPausas-normales': 'Normales',
  'locutorPausas-largas': 'Largas',
  locutorTono: 'Tono',
  locutorTonoGrave: 'Más grave',
  locutorTonoAgudo: 'Más agudo',
  velocidadTitulo: 'Prueba de velocidad',
  velocidadMidiendo: 'Midiendo la velocidad…',
  velocidadRepetir: 'Volver a ejecutar prueba de velocidad',
  velocidadHacer: 'Ejecutar prueba de velocidad',
  velocidadSinMedir: 'Todavía no se ha medido en este equipo.',
  velocidadMedida: 'Medido el',
  velocidadOtroEquipo: 'Este equipo ha cambiado desde entonces: conviene repetirla.',
  velocidadVozRapida: 'lee {n} veces más rápido de lo que se escucha.',
  velocidadVozLenta: 'tarda {n} veces lo que dura lo que dice.',
  velocidadFragmentos: 'Lee {n} fragmentos por segundo.',
  vozOir: 'Oír',
  vozCallar: 'Parar',
  vozPreparando: 'Preparando…',
  vozNoSuena: 'Esta voz no ha podido sonar. Prueba otra vez o elige otra.',
  vozIdioma: 'Idioma de la voz',
  vozElegida: 'Elegida',
  vozLeeTodo: 'Todos tus libros los lee',
  vozAutomatica:
    'A cada libro le toca una voz de su idioma. Si prefieres una para todos, elígela aquí.',
  vozVolverAutomatica: 'Según el idioma del libro',
  vozProbarServicio: 'Probar la voz',
  vozProbarServicioAyuda: 'Envía una frase corta al servicio y la hace sonar.',
  velocidadEnEsteEquipo: 'Velocidad en este equipo',
  velocidadNoSuena:
    'Mide cuánto tarda en preparar la voz. Mientras mide no suena nada; para oírla usa «Oír».',
  vozVoces: 'Voces',
  vozListaParaNarrar: 'Lista: este equipo la mueve mientras lees.',
  'vozMotivo-NO_INSTALADA': 'Falta descargar el modelo.',
  'vozMotivo-NO_CABE':
    'No cabe en el tope de memoria de la IA. Súbelo en IA y Modelos o elige otra voz.',
  'vozMotivo-DEMASIADO_LENTA':
    'Este equipo tarda más en decir un párrafo de lo que dura: se puede narrar en vivo, pero se cortará. Lo recomendado aquí es preparar el capítulo o el libro antes de escucharlo.',
  'vozMotivo-NO_SE_CARGA': 'El modelo está y no se deja cargar. Vuelve a descargarlo.',
  vozNoInstalada: 'El modelo de voz no está descargado.',
  vozQueNoSale: 'Se descarga una vez y después no sale nada de este equipo: la voz se genera aquí.',
  modelos: 'Inteligencia artificial',
  modelosAyuda:
    'La IA es opcional y, de fábrica, funciona en este equipo: lo que lees no sale de aquí salvo que configures un proveedor externo. Para usarla hace falta descargar un modelo, una sola vez.',
  modelosAvisoDeRendimiento:
    'En equipos menos potentes, la IA trabajando de fondo puede ralentizar la aplicación mientras lees. Se detiene sola al desplazarte o pasar página, y puedes pausarla o quitarla cuando quieras.',
  modelosSinMaquina:
    'Este equipo tiene poca memoria para la IA local: puedes descargar un modelo igual, y cada uno dice abajo lo que es probable que pase. El resto de la aplicación funciona igual.',
  modeloNoCabeEnElTope:
    'Con el tope de memoria elegido este modelo no se carga, y la IA queda sin usar. Necesita',
  modelosRecursos: 'Lo que puede gastar',
  iaCalculaEn: 'En este equipo la IA calcula en',
  'iaAcelerador-cpu': 'el procesador',
  'iaAcelerador-cuda': 'la gráfica NVIDIA',
  'iaAcelerador-metal': 'la gráfica integrada',
  iaEdicionRapida:
    'Esta edición no usa las instrucciones rápidas de tu procesador (AVX2); la edición rápida de NB Books genera unas diez veces más deprisa en él.',
  modeloPorQueRecomendado:
    ' Es el que mejor salió en las mediciones de los que este equipo aguanta: los más grandes piden más memoria o más núcleos de los que tiene, o citan peor.',
  modeloPrevision: 'En este equipo, cada resumen o juego de tarjetas tardaría',
  modeloPrevisionEstimada: '(estimado a partir de lo medido en otro equipo).',
  modeloMenosDeUnMinuto: 'menos de un minuto',
  modeloUnos: 'unos',
  modeloMinutos: 'minutos',
  'modeloAviso-SLOW_BUILD':
    'Esta edición de NB Books no usa las instrucciones rápidas de tu procesador (AVX2): funciona, pero unas diez veces más despacio. La edición rápida lo arregla.',
  'modeloAviso-BELOW_RECOMMENDED':
    'Tu equipo está por debajo de lo recomendado para este modelo: funcionará, más despacio o con el equipo más cargado mientras genera.',
  'modeloAviso-EXCEEDS_MACHINE_MEMORY':
    'Este modelo pide más memoria de la que tiene el equipo en total. Se puede elegir, pero lo más probable es que el sistema cierre la aplicación al cargarlo.',
  'modeloAviso-CITES_WORSE':
    'Medido: escribe con más soltura, pero se aleja del texto, y al comprobar sus citas pierde más que el recomendado.',
  modeloConfirmarMemoria:
    'Lo más probable es que el sistema cierre NB Books al cargar este modelo, porque pide más memoria de la que tiene el equipo. Tu lectura está guardada y no se pierde nada, pero se cerrará lo que tengas abierto.',
  modeloUsarIgualmente: 'Usarlo igualmente',
  modeloSubirTope: 'Subir el tope a',
  modelosRecursosAyuda:
    'La IA nunca usa todos los núcleos y calcula con prioridad baja, para que leer siga siendo fluido mientras trabaja.',
  modelosHilos: 'Hilos',
  modelosHilosAyuda: 'Cuántos núcleos del procesador puede ocupar a la vez. Nunca todos.',
  modelosHilosAutomatico: 'Automático',
  modelosDe: 'de',
  modelosMemoriaTope: 'Memoria para un modelo',
  modelosMemoriaAyuda:
    'Un modelo que necesite más no se carga, y con menos memoria calcula en tandas más pequeñas.',
  modelosEnPausaBateria:
    'El trabajo de fondo de la IA espera a que haya más batería o se enchufe el equipo. Lo que pidas sigue funcionando.',
  modelosEnPausaCalor:
    'El trabajo de fondo de la IA espera a que el equipo se enfríe. Lo que pidas sigue funcionando.',
  iaActivo: 'Proveedor activo:',
  iaEn: 'en',
  iaActivoSale: 'Lo que le pidas a la IA sale del equipo hacia ese servicio.',
  iaActivoLocal: 'solo este equipo. Nada de lo que pidas a la IA sale de aquí.',
  'modeloRasgo-fiel': 'Se pega al texto: sus citas resisten la comprobación.',
  'modeloRasgo-prosa': 'Escribe mejor, pero se aleja del texto y pierde citas al comprobarlas.',
  'modeloRasgo-vectores': 'No genera texto: prepara la búsqueda por significado.',
  modeloComoEscribe: 'Cómo escribe',
  modeloEquipo: 'Se recomienda desde',
  modeloEquipoDesde: 'un equipo con',
  modeloEquipoY: 'de memoria y',
  modeloEquipoNucleos: 'núcleos',
  modeloRecomendado: 'Recomendado para este equipo.',
  modeloEnUso: 'Es el que genera ahora.',
  modeloUsarEste: 'Usar este',
  modeloPara: 'Para',
  modeloParaBuscar: 'Buscar por significado',
  modeloParaGenerar: 'Resúmenes, tarjetas y conceptos',
  iaGenerador: 'Quién genera',
  iaGeneradorAyuda:
    'Los resúmenes, las tarjetas y los conceptos del Lector los genera el modelo local o el proveedor externo, el que elijas. Si el elegido no está disponible, no se usa el otro en su lugar.',
  'iaGenerador-local': 'Modelo local',
  'iaGenerador-external': 'Proveedor externo',
  iaExterna: 'Proveedor externo',
  iaExternaAyuda:
    'Opcional. Con un proveedor externo, las funciones que generan texto mandan a ese servicio los fragmentos que necesiten, nunca el documento entero. Los vectores de búsqueda se calculan siempre aquí.',
  iaProtocolo: 'Proveedor',
  'iaProtocolo-none': 'Ninguno',
  'iaProtocolo-openai': 'Compatible con OpenAI',
  'iaProtocolo-anthropic': 'Anthropic',
  iaServidor: 'Servidor',
  iaServidorEjemplo: 'api.openai.com o localhost:11434',
  iaDireccionNoVale:
    'Esta dirección no vale: sin cifrar solo se admite hacia este equipo o la red propia, por dirección numérica.',
  iaModelo: 'Modelo',
  iaClave: 'Clave del servicio',
  iaClaveAyuda:
    'Se guarda en el llavero del sistema, nunca en la base de datos, y solo se envía a este servidor. Un servidor en tu propio equipo no la necesita.',
  iaProbar: 'Probar',
  iaAntesDelPrimerEnvio: 'Antes del primer envío',
  iaSeEnviaraA: 'Esto es exactamente lo que se enviará a',
  iaTamanoDelEnvio: 'Tamaño del envío: {caracteres} caracteres (~{tokens} tokens).',
  iaRetencion:
    'NB Books no controla qué hace con ello quien lo recibe. La clave no aparece aquí porque viaja aparte.',
  iaAutorizarYEnviar: 'Autorizar y enviar',
  iaRespondio: 'Respondió:',
  iaRechazo: 'El servicio rechazó la petición con el código',
  iaRechazoClave: 'Suele ser la clave: falta, no vale o no tiene permiso.',
  iaRechazoModelo: 'Suele ser el modelo o la dirección: no existe en ese servidor.',
  iaRechazoLimite: 'Es un límite de uso del servicio.',
  iaRechazoOtro: 'El servicio no dijo por qué.',
  iaSinConfigurar: 'Falta el servidor o el modelo.',
  iaEnvios: 'Envíos registrados',
  iaEnviosAyuda:
    'Todo lo que ha salido hacia un proveedor externo, entero y tal como salió. Se guarda solo en este equipo.',
  iaSinEnvios: 'No se ha enviado nada.',
  iaSinRespuesta: 'sin respuesta',
  iaBorrarEnvios: 'Borrar el registro',
  iaReportes: 'Lo marcado como incorrecto',
  iaReportesAyuda:
    'Lo que has marcado mal en una salida generada, con la plantilla y el modelo que la hicieron. Se queda aquí: no se manda a ninguna parte, y no lleva el texto de tus libros.',
  iaSinReportes: 'No has marcado nada.',
  iaBorrarReportes: 'Borrar lo marcado',
  iaQuitarReporte: 'Quitar este aviso',
  iaExportarReportes: 'Guardar en un archivo',
  'iaMotivo-falso': 'Dice algo que el libro no dice',
  'iaMotivo-no_viene_a_cuento': 'No viene a cuento',
  'iaMotivo-incompleto': 'Incompleto',
  'iaMotivo-mal_escrito': 'Mal escrito',
  'iaMotivo-otro': 'Otra cosa',
  modeloLicencia: 'Licencia',
  modeloDescarga: 'Descarga',
  modeloMemoria: 'Memoria',
  modeloIdiomas: 'Idiomas',
  modeloDescargando: 'Descargando el modelo',
  modeloCancelar: 'Cancelar la descarga',
  modeloInstalado: 'Instalado y verificado.',
  modeloQuitar: 'Quitar el modelo',
  modeloAntesDeDescargar: 'Antes de descargar',
  modeloDeQuien: 'El modelo es de',
  modeloBajoLicencia: ', no de NB Books, y se distribuye bajo la licencia',
  modeloSeDescargaDe: 'Se descarga de',
  modeloQueSale: 'Qué sale del equipo:',
  modeloNoCabe: 'No cabe en el disco: hacen falta',
  modeloNoCabeLibres: ' y quedan libres',
  modeloAutorizarYDescargar: 'Autorizar y descargar',
  modeloNoDescargar: 'Ahora no',
  modeloRoto: 'Estaba instalado y ya no está entero. Se puede volver a descargar.',
  modeloReinstalar: 'Volver a descargar',
  modeloDescargar: 'Descargar',
  modeloSigueDesde: 'La descarga sigue desde',
  modeloRedDeDistribucion:
    ', la red de distribución de quien sirve el modelo, y necesita su propio permiso.',
  modeloAutorizarYSeguir: 'Autorizar y seguir',
  modeloNoCoincide:
    'Lo descargado no coincide con lo que se revisó, así que no se ha instalado nada.'
};

export type ClaveDeIa = keyof typeof es;

export const TEXTOS_DE_IA: Record<Idioma, Record<ClaveDeIa, string>> = {
  es,
  en: {
    vozOrigen: 'Where the voice comes from',
    vozOrigenAyuda:
      'Four ways to read aloud. The first three run on this computer and send nothing out.',
    'vozOrigen-local': 'From the system',
    'vozOrigen-neural': 'Kokoro',
    'vozOrigen-remote': 'From a service',
    'vozOrigen-announcer': 'Announcers',
    'vozOrigenAyuda-local':
      'The one your system already has. Nothing to download; how it sounds depends on the voices you have installed.',
    'vozOrigenAyuda-announcer':
      'Natural voices in Spanish, English and Portuguese that read with pauses and intonation, run fast on almost any computer and adapt to your taste.',
    'vozOrigenAyuda-neural':
      'The most natural voice in Spanish. It needs a powerful computer: if yours cannot keep up live, prepare the chapter first.',
    'vozOrigenAyuda-remote':
      'A service you set up yourself. The text of each paragraph leaves this computer for wherever you say.',
    locutoresAyuda:
      'Each book is read by whoever you choose for its language. Listen before downloading: the samples are already included.',
    locutoresSinMotor:
      'This installation does not include the announcers’ engine, so they cannot be used here.',
    locutorLee: 'Reading:',
    locutorNinguno: 'None downloaded',
    locutorMujer: 'Woman',
    locutorHombre: 'Man',
    locutorOir: 'Listen to',
    locutorCallar: 'Stop',
    locutorUsar: 'Choose',
    locutorElegido: 'Reads your books',
    locutorComoLeen: 'How they read',
    locutorComoLeenAyuda:
      'Applies to every announcer. It plays as soon as you change it, so you can hear the result.',
    locutorExpresion: 'Expression',
    'locutorExpresion-serena': 'Calm',
    'locutorExpresion-natural': 'Natural',
    'locutorExpresion-viva': 'Lively',
    locutorPausas: 'Pauses',
    'locutorPausas-cortas': 'Short',
    'locutorPausas-normales': 'Normal',
    'locutorPausas-largas': 'Long',
    locutorTono: 'Pitch',
    locutorTonoGrave: 'Lower',
    locutorTonoAgudo: 'Higher',
    velocidadTitulo: 'Speed test',
    velocidadMidiendo: 'Measuring speed…',
    velocidadRepetir: 'Run speed test again',
    velocidadHacer: 'Run speed test',
    velocidadSinMedir: 'Not measured on this computer yet.',
    velocidadMedida: 'Measured on',
    velocidadOtroEquipo: 'This computer has changed since then: it is worth running it again.',
    velocidadVozRapida: 'reads {n} times faster than you listen.',
    velocidadVozLenta: 'takes {n} times as long as what it says.',
    velocidadFragmentos: 'Reads {n} passages per second.',
    vozOir: 'Listen',
    vozCallar: 'Stop',
    vozPreparando: 'Preparing…',
    vozNoSuena: 'This voice could not be played. Try again or choose another one.',
    vozIdioma: 'Voice language',
    vozElegida: 'Chosen',
    vozLeeTodo: 'All your books are read by',
    vozAutomatica:
      'Each book gets a voice in its own language. If you prefer one for all of them, choose it here.',
    vozVolverAutomatica: 'Match the book’s language',
    vozProbarServicio: 'Try the voice',
    vozProbarServicioAyuda: 'Sends a short sentence to the service and plays it.',
    velocidadEnEsteEquipo: 'Speed on this computer',
    velocidadNoSuena:
      'Measures how long the voice takes to prepare. Nothing plays while it measures; to hear it, use “Listen”.',
    vozVoces: 'Voices',
    vozListaParaNarrar: 'Ready: this computer runs it while you read.',
    'vozMotivo-NO_INSTALADA': 'The model still has to be downloaded.',
    'vozMotivo-NO_CABE':
      'It does not fit the AI memory cap. Raise it under AI and Models, or pick another voice.',
    'vozMotivo-DEMASIADO_LENTA':
      'This computer takes longer to say a paragraph than the paragraph lasts: live narration works, but it will stutter. What we recommend here is preparing the chapter or the book before listening.',
    'vozMotivo-NO_SE_CARGA': 'The model is there and will not load. Download it again.',
    vozNoInstalada: 'The voice model has not been downloaded.',
    vozQueNoSale:
      'It is downloaded once and after that nothing leaves this computer: the voice is generated here.',
    modelos: 'Artificial intelligence',
    modelosAyuda:
      'AI is optional and, by default, runs on this device: what you read does not leave it unless you set up an external provider. To use it, a model has to be downloaded, once.',
    modelosAvisoDeRendimiento:
      'On less powerful computers, AI working in the background can slow the application down while you read. It pauses on its own when you scroll or turn the page, and you can pause or remove it at any time.',
    modelosSinMaquina:
      'This device is short on memory for local AI: you can still download a model, and each one says below what is likely to happen. The rest of the application works the same.',
    modeloNoCabeEnElTope:
      'With the chosen memory limit this model does not load, and AI stays unused. It needs',
    modelosRecursos: 'What it can use',
    iaCalculaEn: 'On this machine the AI computes on',
    'iaAcelerador-cpu': 'the processor',
    'iaAcelerador-cuda': 'the NVIDIA graphics card',
    'iaAcelerador-metal': 'the integrated graphics',
    iaEdicionRapida:
      "This edition does not use your processor's fast instructions (AVX2); the fast edition of NB Books generates about ten times faster on it.",
    modeloPorQueRecomendado:
      ' It is the one that measured best among those this machine can run: the larger ones need more memory or cores than it has, or cite worse.',
    modeloPrevision: 'On this machine, each summary or set of cards would take',
    modeloPrevisionEstimada: '(estimated from what was measured on another machine).',
    modeloMenosDeUnMinuto: 'less than a minute',
    modeloUnos: 'about',
    modeloMinutos: 'minutes',
    'modeloAviso-SLOW_BUILD':
      "This edition of NB Books does not use your processor's fast instructions (AVX2): it works, but about ten times slower. The fast edition fixes that.",
    'modeloAviso-BELOW_RECOMMENDED':
      'Your machine is below what is recommended for this model: it will work, more slowly or with the machine busier while it generates.',
    'modeloAviso-EXCEEDS_MACHINE_MEMORY':
      'This model needs more memory than the machine has in total. You can choose it, but the system will most likely close the app when it loads.',
    'modeloAviso-CITES_WORSE':
      'Measured: it writes more fluently, but drifts from the text, and loses more citations than the recommended one when they are checked.',
    modeloConfirmarMemoria:
      'The system will most likely close NB Books when it loads this model, because it needs more memory than the machine has. Your reading is saved and nothing is lost, but whatever you have open will close.',
    modeloUsarIgualmente: 'Use it anyway',
    modeloSubirTope: 'Raise the limit to',
    modelosRecursosAyuda:
      'AI never takes every core and runs at low priority, so reading stays smooth while it works.',
    modelosHilos: 'Threads',
    modelosHilosAyuda: 'How many processor cores it can use at once. Never all of them.',
    modelosHilosAutomatico: 'Automatic',
    modelosDe: 'of',
    modelosMemoriaTope: 'Memory for a model',
    modelosMemoriaAyuda:
      'A model that needs more does not load, and with less memory it works in smaller batches.',
    modelosEnPausaBateria:
      'Background AI work waits for more battery or for the computer to be plugged in. What you ask for still works.',
    modelosEnPausaCalor:
      'Background AI work waits for the computer to cool down. What you ask for still works.',
    iaActivo: 'Active provider:',
    iaEn: 'on',
    iaActivoSale: 'What you ask the AI leaves this computer for that service.',
    iaActivoLocal: 'this computer only. Nothing you ask the AI leaves it.',
    'modeloRasgo-fiel': 'Stays close to the text: its citations survive checking.',
    'modeloRasgo-prosa':
      'Writes better, but drifts from the text and loses citations when checked.',
    'modeloRasgo-vectores': 'Does not generate text: it prepares search by meaning.',
    modeloComoEscribe: 'How it writes',
    modeloEquipo: 'Recommended from',
    modeloEquipoDesde: 'a machine with',
    modeloEquipoY: 'of memory and',
    modeloEquipoNucleos: 'cores',
    modeloRecomendado: 'Recommended for this machine.',
    modeloEnUso: 'This is the one generating now.',
    modeloUsarEste: 'Use this one',
    modeloPara: 'For',
    modeloParaBuscar: 'Searching by meaning',
    modeloParaGenerar: 'Summaries, flashcards and concepts',
    iaGenerador: 'Who generates',
    iaGeneradorAyuda:
      'Summaries, flashcards and concepts in the Reader are generated by the local model or the external provider, whichever you choose. If the chosen one is unavailable, the other is not used instead.',
    'iaGenerador-local': 'Local model',
    'iaGenerador-external': 'External provider',
    iaExterna: 'External provider',
    iaExternaAyuda:
      'Optional. With an external provider, features that generate text send that service the passages they need, never the whole document. Search vectors are always computed here.',
    iaProtocolo: 'Provider',
    'iaProtocolo-none': 'None',
    'iaProtocolo-openai': 'OpenAI compatible',
    'iaProtocolo-anthropic': 'Anthropic',
    iaServidor: 'Server',
    iaServidorEjemplo: 'api.openai.com or localhost:11434',
    iaDireccionNoVale:
      'This address is not allowed: unencrypted connections are only accepted to this computer or your own network, by numeric address.',
    iaModelo: 'Model',
    iaClave: 'Service key',
    iaClaveAyuda:
      'Stored in the system keyring, never in the database, and only sent to this server. A server on your own computer does not need one.',
    iaProbar: 'Test',
    iaAntesDelPrimerEnvio: 'Before the first request',
    iaSeEnviaraA: 'This is exactly what will be sent to',
    iaTamanoDelEnvio: 'Payload size: {caracteres} characters (~{tokens} tokens).',
    iaRetencion:
      'NB Books does not control what the recipient does with it. The key is not shown here because it travels separately.',
    iaAutorizarYEnviar: 'Allow and send',
    iaRespondio: 'It answered:',
    iaRechazo: 'The service rejected the request with code',
    iaRechazoClave: 'Usually the key: missing, invalid or without permission.',
    iaRechazoModelo: 'Usually the model or the address: it does not exist on that server.',
    iaRechazoLimite: 'It is a usage limit of the service.',
    iaRechazoOtro: 'The service did not say why.',
    iaSinConfigurar: 'The server or the model is missing.',
    iaEnvios: 'Logged requests',
    iaEnviosAyuda:
      'Everything that has been sent to an external provider, in full and exactly as it left. Kept only on this computer.',
    iaSinEnvios: 'Nothing has been sent.',
    iaSinRespuesta: 'no response',
    iaBorrarEnvios: 'Clear the log',
    iaReportes: 'What you flagged as wrong',
    iaReportesAyuda:
      'What you flagged in a generated output, with the template and model that made it. It stays here: nothing is sent anywhere, and it does not carry the text of your books.',
    iaSinReportes: 'You have not flagged anything.',
    iaBorrarReportes: 'Delete what was flagged',
    iaQuitarReporte: 'Remove this flag',
    iaExportarReportes: 'Save to a file',
    'iaMotivo-falso': 'Says something the book does not say',
    'iaMotivo-no_viene_a_cuento': 'Beside the point',
    'iaMotivo-incompleto': 'Incomplete',
    'iaMotivo-mal_escrito': 'Badly written',
    'iaMotivo-otro': 'Something else',
    modeloLicencia: 'Licence',
    modeloDescarga: 'Download',
    modeloMemoria: 'Memory',
    modeloIdiomas: 'Languages',
    modeloDescargando: 'Downloading the model',
    modeloCancelar: 'Cancel the download',
    modeloInstalado: 'Installed and verified.',
    modeloQuitar: 'Remove the model',
    modeloAntesDeDescargar: 'Before downloading',
    modeloDeQuien: 'The model belongs to',
    modeloBajoLicencia: ', not to NB Books, and is distributed under the licence',
    modeloSeDescargaDe: 'It is downloaded from',
    modeloQueSale: 'What leaves this device:',
    modeloNoCabe: 'It does not fit on the disk: it needs',
    modeloNoCabeLibres: ' and there are free',
    modeloAutorizarYDescargar: 'Allow and download',
    modeloNoDescargar: 'Not now',
    modeloRoto: 'It was installed and is no longer complete. It can be downloaded again.',
    modeloReinstalar: 'Download again',
    modeloDescargar: 'Download',
    modeloSigueDesde: 'The download continues from',
    modeloRedDeDistribucion:
      ', the distribution network of whoever serves the model, and it needs its own permission.',
    modeloAutorizarYSeguir: 'Allow and continue',
    modeloNoCoincide:
      'What was downloaded does not match what was reviewed, so nothing has been installed.'
  },
  pt: {
    vozOrigen: 'De onde vem a voz',
    vozOrigenAyuda:
      'Quatro formas de ler em voz alta. As três primeiras funcionam neste computador e não enviam nada para fora.',
    'vozOrigen-local': 'Do sistema',
    'vozOrigen-neural': 'Kokoro',
    'vozOrigen-remote': 'De um serviço',
    'vozOrigen-announcer': 'Locutores',
    'vozOrigenAyuda-local':
      'A que o teu sistema já traz. Não é preciso baixar nada; como soa depende das vozes que tens instaladas.',
    'vozOrigenAyuda-announcer':
      'Vozes naturais em espanhol, inglês e português que leem com pausas e entoação, são rápidas em quase qualquer computador e ajustam-se ao teu gosto.',
    'vozOrigenAyuda-neural':
      'A voz mais natural em espanhol. Pede um computador potente: se o teu não a acompanha ao vivo, prepara antes o capítulo.',
    'vozOrigenAyuda-remote':
      'A de um serviço configurado por ti. O texto de cada parágrafo sai deste computador para onde disseres.',
    locutoresAyuda:
      'Cada livro é lido por quem escolheres para o idioma dele. Ouve antes de baixar: as amostras já vêm incluídas.',
    locutoresSinMotor:
      'Esta instalação não traz o motor dos locutores, por isso não se podem usar aqui.',
    locutorLee: 'Lê',
    locutorNinguno: 'Nenhum baixado',
    locutorMujer: 'Mulher',
    locutorHombre: 'Homem',
    locutorOir: 'Ouvir',
    locutorCallar: 'Parar',
    locutorUsar: 'Escolher',
    locutorElegido: 'Lê os teus livros',
    locutorComoLeen: 'Como leem',
    locutorComoLeenAyuda:
      'Vale para todos os locutores. Ao mudar ouve-se logo, para saberes como fica.',
    locutorExpresion: 'Expressão',
    'locutorExpresion-serena': 'Serena',
    'locutorExpresion-natural': 'Natural',
    'locutorExpresion-viva': 'Viva',
    locutorPausas: 'Pausas',
    'locutorPausas-cortas': 'Curtas',
    'locutorPausas-normales': 'Normais',
    'locutorPausas-largas': 'Longas',
    locutorTono: 'Tom',
    locutorTonoGrave: 'Mais grave',
    locutorTonoAgudo: 'Mais agudo',
    velocidadTitulo: 'Teste de velocidade',
    velocidadMidiendo: 'A medir a velocidade…',
    velocidadRepetir: 'Voltar a executar o teste de velocidade',
    velocidadHacer: 'Executar o teste de velocidade',
    velocidadSinMedir: 'Ainda não foi medido neste computador.',
    velocidadMedida: 'Medido em',
    velocidadOtroEquipo: 'Este computador mudou desde então: convém repeti-lo.',
    velocidadVozRapida: 'lê {n} vezes mais rápido do que se ouve.',
    velocidadVozLenta: 'demora {n} vezes o que dura o que diz.',
    velocidadFragmentos: 'Lê {n} trechos por segundo.',
    vozOir: 'Ouvir',
    vozCallar: 'Parar',
    vozPreparando: 'A preparar…',
    vozNoSuena: 'Não foi possível ouvir esta voz. Tenta outra vez ou escolhe outra.',
    vozIdioma: 'Idioma da voz',
    vozElegida: 'Escolhida',
    vozLeeTodo: 'Todos os teus livros são lidos por',
    vozAutomatica:
      'Cada livro recebe uma voz do seu idioma. Se preferes uma para todos, escolhe-a aqui.',
    vozVolverAutomatica: 'Conforme o idioma do livro',
    vozProbarServicio: 'Experimentar a voz',
    vozProbarServicioAyuda: 'Envia uma frase curta ao serviço e reproduz o resultado.',
    velocidadEnEsteEquipo: 'Velocidade neste computador',
    velocidadNoSuena:
      'Mede quanto demora a preparar a voz. Enquanto mede não se ouve nada; para a ouvir usa «Ouvir».',
    vozVoces: 'Vozes',
    vozListaParaNarrar: 'Pronta: este computador dá conta dela enquanto lês.',
    'vozMotivo-NO_INSTALADA': 'Falta baixar o modelo.',
    'vozMotivo-NO_CABE':
      'Não cabe no limite de memória da IA. Aumenta-o em IA e Modelos ou escolhe outra voz.',
    'vozMotivo-DEMASIADO_LENTA':
      'Este computador demora mais a dizer um parágrafo do que o parágrafo dura: dá para narrar ao vivo, mas vai cortar. O recomendado aqui é preparar o capítulo ou o livro antes de ouvir.',
    'vozMotivo-NO_SE_CARGA': 'O modelo está e não se deixa carregar. Baixa-o outra vez.',
    vozNoInstalada: 'O modelo de voz não está baixado.',
    vozQueNoSale: 'Baixa-se uma vez e depois nada sai deste computador: a voz é gerada aqui.',
    modelos: 'Inteligência artificial',
    modelosAyuda:
      'A IA é opcional e, de fábrica, funciona neste equipamento: o que você lê não sai daqui, a menos que configure um fornecedor externo. Para usá-la é preciso baixar um modelo, uma única vez.',
    modelosAvisoDeRendimiento:
      'Em computadores menos potentes, a IA a trabalhar em segundo plano pode tornar a aplicação mais lenta enquanto lê. Pára sozinha ao deslocar ou virar a página, e pode pausá-la ou retirá-la quando quiser.',
    modelosSinMaquina:
      'Este equipamento tem pouca memória para a IA local: podes baixar um modelo na mesma, e cada um diz abaixo o que é provável que aconteça. O resto do aplicativo funciona igual.',
    modeloNoCabeEnElTope:
      'Com o limite de memória escolhido este modelo não é carregado, e a IA fica sem uso. Precisa de',
    modelosRecursos: 'O Que Pode Gastar',
    iaCalculaEn: 'Neste equipamento a IA calcula',
    'iaAcelerador-cpu': 'no processador',
    'iaAcelerador-cuda': 'na placa gráfica NVIDIA',
    'iaAcelerador-metal': 'na gráfica integrada',
    iaEdicionRapida:
      'Esta edição não usa as instruções rápidas do teu processador (AVX2); a edição rápida do NB Books gera umas dez vezes mais depressa nele.',
    modeloPorQueRecomendado:
      ' É o que melhor se saiu nas medições entre os que este equipamento aguenta: os maiores pedem mais memória ou mais núcleos do que ele tem, ou citam pior.',
    modeloPrevision: 'Neste equipamento, cada resumo ou conjunto de cartões demoraria',
    modeloPrevisionEstimada: '(estimado a partir do que se mediu noutro equipamento).',
    modeloMenosDeUnMinuto: 'menos de um minuto',
    modeloUnos: 'uns',
    modeloMinutos: 'minutos',
    'modeloAviso-SLOW_BUILD':
      'Esta edição do NB Books não usa as instruções rápidas do teu processador (AVX2): funciona, mas umas dez vezes mais devagar. A edição rápida resolve isso.',
    'modeloAviso-BELOW_RECOMMENDED':
      'O teu equipamento está abaixo do recomendado para este modelo: vai funcionar, mais devagar ou com o equipamento mais ocupado enquanto gera.',
    'modeloAviso-EXCEEDS_MACHINE_MEMORY':
      'Este modelo pede mais memória do que o equipamento tem no total. Pode ser escolhido, mas o mais provável é o sistema fechar a aplicação ao carregá-lo.',
    'modeloAviso-CITES_WORSE':
      'Medido: escreve com mais fluidez, mas afasta-se do texto, e ao verificar as citações perde mais do que o recomendado.',
    modeloConfirmarMemoria:
      'O mais provável é o sistema fechar o NB Books ao carregar este modelo, porque pede mais memória do que o equipamento tem. A tua leitura está guardada e não se perde nada, mas fecha-se o que tiveres aberto.',
    modeloUsarIgualmente: 'Usar na mesma',
    modeloSubirTope: 'Subir o limite para',
    modelosRecursosAyuda:
      'A IA nunca usa todos os núcleos e calcula com prioridade baixa, para que a leitura continue fluida enquanto trabalha.',
    modelosHilos: 'Threads',
    modelosHilosAyuda: 'Quantos núcleos do processador pode ocupar ao mesmo tempo. Nunca todos.',
    modelosHilosAutomatico: 'Automático',
    modelosDe: 'de',
    modelosMemoriaTope: 'Memória para um modelo',
    modelosMemoriaAyuda:
      'Um modelo que precise de mais não é carregado, e com menos memória calcula em lotes menores.',
    modelosEnPausaBateria:
      'O trabalho de fundo da IA espera por mais bateria ou que o computador seja ligado à corrente. O que pedir continua a funcionar.',
    modelosEnPausaCalor:
      'O trabalho de fundo da IA espera que o computador arrefeça. O que pedir continua a funcionar.',
    iaActivo: 'Fornecedor ativo:',
    iaEn: 'em',
    iaActivoSale: 'O que pedir à IA sai do computador para esse serviço.',
    iaActivoLocal: 'apenas este computador. Nada do que pedir à IA sai daqui.',
    'modeloRasgo-fiel': 'Cola-se ao texto: as suas citações resistem à verificação.',
    'modeloRasgo-prosa': 'Escreve melhor, mas afasta-se do texto e perde citações ao verificá-las.',
    'modeloRasgo-vectores': 'Não gera texto: prepara a pesquisa por significado.',
    modeloComoEscribe: 'Como escreve',
    modeloEquipo: 'Recomendado A partir de',
    modeloEquipoDesde: 'um equipamento com',
    modeloEquipoY: 'de memória e',
    modeloEquipoNucleos: 'núcleos',
    modeloRecomendado: 'Recomendado para este equipamento.',
    modeloEnUso: 'É o que gera agora.',
    modeloUsarEste: 'Usar este',
    modeloPara: 'Para',
    modeloParaBuscar: 'Pesquisar por significado',
    modeloParaGenerar: 'Resumos, cartões e conceitos',
    iaGenerador: 'Quem gera',
    iaGeneradorAyuda:
      'Os resumos, cartões e conceitos do Leitor são gerados pelo modelo local ou pelo fornecedor externo, o que você escolher. Se o escolhido não estiver disponível, o outro não é usado no lugar.',
    'iaGenerador-local': 'Modelo local',
    'iaGenerador-external': 'Fornecedor externo',
    iaExterna: 'Fornecedor externo',
    iaExternaAyuda:
      'Opcional. Com um fornecedor externo, as funções que geram texto enviam a esse serviço os fragmentos de que precisam, nunca o documento inteiro. Os vetores de pesquisa são sempre calculados aqui.',
    iaProtocolo: 'Fornecedor',
    'iaProtocolo-none': 'Nenhum',
    'iaProtocolo-openai': 'Compatível com OpenAI',
    'iaProtocolo-anthropic': 'Anthropic',
    iaServidor: 'Servidor',
    iaServidorEjemplo: 'api.openai.com ou localhost:11434',
    iaDireccionNoVale:
      'Este endereço não é válido: sem cifra só se aceita para este computador ou a rede própria, por endereço numérico.',
    iaModelo: 'Modelo',
    iaClave: 'Chave do serviço',
    iaClaveAyuda:
      'Guarda-se no chaveiro do sistema, nunca na base de dados, e só se envia a este servidor. Um servidor no seu próprio computador não precisa dela.',
    iaProbar: 'Testar',
    iaAntesDelPrimerEnvio: 'Antes do primeiro envio',
    iaSeEnviaraA: 'Isto é exatamente o que será enviado para',
    iaTamanoDelEnvio: 'Tamanho do envio: {caracteres} caracteres (~{tokens} tokens).',
    iaRetencion:
      'O NB Books não controla o que quem o recebe faz com isso. A chave não aparece aqui porque viaja à parte.',
    iaAutorizarYEnviar: 'Autorizar e enviar',
    iaRespondio: 'Respondeu:',
    iaRechazo: 'O serviço recusou o pedido com o código',
    iaRechazoClave: 'Costuma ser a chave: falta, não é válida ou não tem permissão.',
    iaRechazoModelo: 'Costuma ser o modelo ou o endereço: não existe nesse servidor.',
    iaRechazoLimite: 'É um limite de uso do serviço.',
    iaRechazoOtro: 'O serviço não disse porquê.',
    iaSinConfigurar: 'Falta o servidor ou o modelo.',
    iaEnvios: 'Envios registados',
    iaEnviosAyuda:
      'Tudo o que saiu para um fornecedor externo, inteiro e tal como saiu. Guarda-se só neste computador.',
    iaSinEnvios: 'Não foi enviado nada.',
    iaSinRespuesta: 'sem resposta',
    iaBorrarEnvios: 'Apagar o registo',
    iaReportes: 'O Que Marcaste como Errado',
    iaReportesAyuda:
      'O que marcaste numa saída gerada, com o guião e o modelo que a fizeram. Fica aqui: não se manda para lado nenhum e não leva o texto dos teus livros.',
    iaSinReportes: 'Não marcaste nada.',
    iaBorrarReportes: 'Apagar o marcado',
    iaQuitarReporte: 'Remover este aviso',
    iaExportarReportes: 'Guardar num ficheiro',
    'iaMotivo-falso': 'Diz algo que o livro não diz',
    'iaMotivo-no_viene_a_cuento': 'Não vem ao caso',
    'iaMotivo-incompleto': 'Incompleto',
    'iaMotivo-mal_escrito': 'Mal escrito',
    'iaMotivo-otro': 'Outra coisa',
    modeloLicencia: 'Licença',
    modeloDescarga: 'Download',
    modeloMemoria: 'Memória',
    modeloIdiomas: 'Idiomas',
    modeloDescargando: 'Baixando o modelo',
    modeloCancelar: 'Cancelar o download',
    modeloInstalado: 'Instalado e verificado.',
    modeloQuitar: 'Remover o modelo',
    modeloAntesDeDescargar: 'Antes de baixar',
    modeloDeQuien: 'O modelo é de',
    modeloBajoLicencia: ', não do NB Books, e é distribuído sob a licença',
    modeloSeDescargaDe: 'É baixado de',
    modeloQueSale: 'O que sai do equipamento:',
    modeloNoCabe: 'Não cabe no disco: são necessários',
    modeloNoCabeLibres: ' e restam livres',
    modeloAutorizarYDescargar: 'Autorizar e baixar',
    modeloNoDescargar: 'Agora não',
    modeloRoto: 'Estava instalado e já não está completo. Pode ser baixado de novo.',
    modeloReinstalar: 'Baixar de novo',
    modeloDescargar: 'Baixar',
    modeloSigueDesde: 'O download continua a partir de',
    modeloRedDeDistribucion:
      ', a rede de distribuição de quem serve o modelo, e precisa da sua própria permissão.',
    modeloAutorizarYSeguir: 'Autorizar e continuar',
    modeloNoCoincide:
      'O que foi baixado não coincide com o que foi revisado, então nada foi instalado.'
  }
};
