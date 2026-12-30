/**
 * Los textos de los paneles y vistas que se cargan aparte, en los tres idiomas:
 * la barra de lectura, los paneles del lector (libro, modos, consulta, voz), el de
 * importar, la pestaña de colecciones y la página de cada autor.
 *
 * # Por qué no están en el diccionario de cada idioma
 *
 * Por lo mismo que `audio.ts` y `lector.ts`: el diccionario español entra en el
 * paquete de arranque, que tiene un presupuesto de 250 KB (`performance-budgets.md`,
 * sección 4.11), y ninguno de estos grupos lo usa nada de lo que se pinta al abrir.
 * Con ellos dentro, y con la página de autor y el historial de lectura, el arranque
 * pasaba a 254,4 KB.
 *
 * Se conservan los nombres de grupo del diccionario (`voz`, `consulta`…) para que
 * las pruebas de `i18n.test.ts` les apliquen las mismas reglas con las mismas rutas.
 * El español manda: los otros dos tienen que tener sus mismas claves, y el tipo lo
 * exige.
 */

import type { Idioma } from '../diccionario';

const es = {
  barraLectura: {
    region: 'Barra de lectura',
    volverAlLector: 'Volver al lector',
    continuarLectura: 'Continuar lectura',
    dondeEstoy: '¿Dónde estoy? e índice',
    estudio: 'Abrir estudio',
    marcadorRapido: 'Guardar marcador',
    audiolibros: 'Preparador de audiolibros',
    reproducirVoz: 'Leer en voz alta',
    pausarVoz: 'Pausar lectura en voz alta',
    fragmentoAnterior: 'Fragmento anterior',
    fragmentoSiguiente: 'Fragmento siguiente',
    velocidadVoz: 'Velocidad de voz',
    progreso: 'Progreso de la lectura',
    cerrarLibro: 'Cerrar el libro',
    salirInmersion: 'Salir de pantalla completa',
    lenguajeVisual: 'Lenguaje de diseño',
    lenguajeVisualAyuda: 'Cambia la geometría y elevación sin alterar los colores del tema.',
    tipografiaInterfaz: 'Tipografía',
    tipografiaInterfazAyuda: 'Todas las familias viajan dentro de la aplicación.',
    catalogoTemas: 'Catálogo de 100 Temas',
    catalogoTemasAyuda: 'Temas propios de NB Books, del resto de la suite y estilos personales.',
    buscarTema: 'Filtrar temas por nombre',
    grupoBooks: 'NB Books',
    grupoSuite: 'Suite NB digital',
    grupoPersonal: 'Estilos personales'
  },
  libro: {
    distribucion: 'Distribución de lectura',
    paginaCentrada: 'Página centrada',
    anchoCompleto: 'Ancho completo',
    unidadCaracteres: ' caracteres',
    familia: 'Tipografía',
    sistema: 'La del sistema',
    serif: 'Con remates',
    'sans-serif': 'Sin remates',
    cuerpo: 'Tamaño de la letra',
    interlineado: 'Interlineado',
    margen: 'Márgenes',
    ancho: 'Ancho de línea',
    alineacion: 'Alineación del texto',
    'alineacion-izquierda': 'A la izquierda',
    'alineacion-centro': 'Centrado',
    'alineacion-derecha': 'A la derecha',
    'alineacion-justificado': 'Justificado',
    paginado: 'Pasar páginas en lugar de desplazar'
  },
  modosDeLectura: {
    dia: 'Día',
    sepia: 'Sepia',
    nocturno: 'Nocturno',
    altoContraste: 'Alto contraste',
    papelMonocromo: 'Papel monocromo',
    papelAtenuado: 'Papel atenuado'
  },
  colecciones: {
    anadirObras: 'Añadir obras',
    titulo: 'Colecciones',
    nueva: 'Nueva colección',
    nombre: 'Nombre de la colección',
    crear: 'Crear',
    cancelar: 'Cancelar',
    renombrar: 'Cambiar el nombre',
    guardar: 'Guardar',
    borrar: 'Borrar',
    borrarPregunta: '¿Borrar esta colección? Sus libros se quedan en la biblioteca.',
    vacio: 'Todavía no tienes colecciones. Crea una y añade libros desde su ficha.',
    repetido: 'Ya tienes una colección con ese nombre.',
    sinNombre: 'Ponle un nombre.',
    verToda: 'Ver toda la biblioteca',
    cargando: 'Cargando'
  },
  importar: {
    elegirCarpeta: 'Elegir carpeta',
    elegirArchivos: 'Elegir documentos',
    ruta: 'Ruta',
    ayuda: 'La dirección completa de un archivo o de una carpeta.',
    ayudaSinElegir:
      'La dirección completa de un archivo o de una carpeta. También puedes soltar archivos sobre la ventana.',
    documentosAyuda: 'EPUB, PDF o CBZ. También puedes soltarlos sobre la ventana.',
    copiar: 'Copiar a la biblioteca',
    copiarAyuda: 'Sin copiar, el documento se queda donde está y solo se registra.',
    importar: 'Añadir libros',
    trabajando: 'Importando',
    resultado: 'Resultado',
    nuevos: 'nuevos',
    yaEstaban: 'ya estaban',
    rechazados: 'rechazados',
    revisados: 'revisados',
    cancelar: 'Cancelar',
    enMarcha: 'Importando. Puedes seguir usando la aplicación.',
    de: 'de',
    cancelada: 'Importación cancelada.',
    quedoAMedias:
      'Quedó una importación a medias. Continuarla no duplica nada: lo que ya entró se reconoce y se salta.',
    continuar: 'Continuar',
    descartar: 'Descartar',
    ultimaImportacion: 'En la última importación',
    seListanLosPrimeros: 'se listan los primeros'
  },
  consulta: {
    consultando: 'Consultando',
    sinResultados: 'No hay resultados para esta consulta.',
    sinProveedores: 'No hay proveedores de consulta disponibles.',
    fallo: 'No se pudo consultar.',
    otraPalabra: 'Otra palabra del párrafo',
    permitir: 'Permitir esta consulta',
    irAAjustes: 'Abrir ajustes',
    seEnvia: 'Se enviará:',
    seEnviaDesconocido: 'el texto que selecciones',
    omitidos: 'Se quedaron fuera',
    'omitido-languageUnsupported': 'No cubre el idioma de este documento.',
    'omitido-networkDisabled': 'Está puesto el modo sin red, así que no salió nada.',
    'omitido-networkNotAllowed': 'Falta autorizar este destino.',
    'omitido-failed': 'No respondió.',
    'clase-dictionary': 'Definición',
    'clase-encyclopedia': 'Enciclopedia',
    'clase-translation': 'Traducción'
  },
  voz: {
    controles: 'Lectura en voz alta',
    leer: 'Leer en voz alta',
    pausar: 'Pausar',
    parar: 'Parar',
    velocidad: 'Velocidad',
    voz: 'Voz',
    aqui: 'La voz se calcula en este equipo y no sale nada de él.',
    elegirOrigen: 'De dónde sale la voz',
    'sin-locutores':
      'No hay ningún locutor descargado. Elige uno en Ajustes, en Voz: puedes oírlos antes.',
    local: 'La voz es la del sistema y no sale nada de este equipo.',
    remota:
      'El texto de cada párrafo sale de este equipo hacia el servicio que configuraste. Se cambia en Ajustes.',
    vieneDe: 'La narración viene de',
    loPermitiste: 'Lo autorizaste desde Ajustes.',
    servicioSinNombre: 'un servicio configurado por ti',
    pausarReiniciando: 'Pausar',
    'sin-sintesis':
      'Este sistema no trae síntesis de voz, así que no se puede leer en voz alta aquí.',
    'sin-sintetizador':
      'Falta el sintetizador del sistema. Se instala con el gestor de paquetes: en Arch y derivadas, sudo pacman -S speech-dispatcher espeak-ng; en Debian y Ubuntu, sudo apt install speech-dispatcher espeak-ng; en Fedora, sudo dnf install speech-dispatcher espeak-ng. Después hay que volver a abrir la aplicación.',
    'sin-voces':
      'No hay ninguna voz instalada en el sistema. Instala una y vuelve a abrir este panel.',
    'sin-recursos': 'Este equipo no tiene recursos suficientes para esta voz.',
    lentaEnVivo:
      'Este equipo dice cada párrafo más despacio de lo que dura, así que en vivo se cortará',
    factorMedido: 'factor medido:',
    lentaRecomendado: 'Lo recomendado aquí es preparar el capítulo antes de escucharlo.',
    'sin-servicio':
      'Has elegido una voz de un servicio y todavía no has dicho cuál. Se configura en Ajustes, en Voz.',
    sinSintesis: 'No se puede leer en voz alta en este sistema.'
  },
  autor: {
    autorRotulo: 'Autor',
    autorLeyendo: 'Leyendo',
    autorTerminados: 'Terminados',
    autorAvance: '{leidos} de {total} libros terminados',
    autorVerLista: 'Ver en la lista',
    autorMasLibros: 'Se ven {n} de {total}. La lista los tiene todos, con orden y filtros.',
    autorUnoSuyo: '1 libro suyo',
    autorVariosSuyos: '{n} libros suyos'
  }
};

const en: typeof es = {
  barraLectura: {
    region: 'Reading bar',
    volverAlLector: 'Return to reader',
    continuarLectura: 'Continue reading',
    dondeEstoy: 'Where am I? and contents',
    estudio: 'Open study',
    marcadorRapido: 'Save bookmark',
    audiolibros: 'Audiobook preparer',
    reproducirVoz: 'Read aloud',
    pausarVoz: 'Pause read aloud',
    fragmentoAnterior: 'Previous segment',
    fragmentoSiguiente: 'Next segment',
    velocidadVoz: 'Voice speed',
    progreso: 'Reading progress',
    cerrarLibro: 'Close book',
    salirInmersion: 'Exit fullscreen',
    lenguajeVisual: 'Design language',
    lenguajeVisualAyuda: 'Changes geometry and elevation without altering theme colors.',
    tipografiaInterfaz: 'Typeface',
    tipografiaInterfazAyuda: 'All font families are bundled inside the application.',
    catalogoTemas: '100-Theme Catalog',
    catalogoTemasAyuda: 'NB Books themes, other suite apps, and personal styles.',
    buscarTema: 'Filter themes by name',
    grupoBooks: 'NB Books',
    grupoSuite: 'NB Digital Suite',
    grupoPersonal: 'Personal styles'
  },
  libro: {
    distribucion: 'Reading layout',
    paginaCentrada: 'Centred page',
    anchoCompleto: 'Full width',
    unidadCaracteres: ' characters',
    familia: 'Typeface',
    sistema: "The system's",
    serif: 'Serif',
    'sans-serif': 'Sans serif',
    cuerpo: 'Text size',
    interlineado: 'Line spacing',
    margen: 'Margins',
    ancho: 'Line width',
    alineacion: 'Text alignment',
    'alineacion-izquierda': 'Left',
    'alineacion-centro': 'Centred',
    'alineacion-derecha': 'Right',
    'alineacion-justificado': 'Justified',
    paginado: 'Turn pages instead of scrolling'
  },
  modosDeLectura: {
    dia: 'Day',
    sepia: 'Sepia',
    nocturno: 'Night',
    altoContraste: 'High contrast',
    papelMonocromo: 'Monochrome paper',
    papelAtenuado: 'Dimmed paper'
  },
  colecciones: {
    anadirObras: 'Add works',
    titulo: 'Collections',
    nueva: 'New collection',
    nombre: 'Collection name',
    crear: 'Create',
    cancelar: 'Cancel',
    renombrar: 'Rename',
    guardar: 'Save',
    borrar: 'Delete',
    borrarPregunta: 'Delete this collection? Its books stay in your library.',
    vacio: 'You have no collections yet. Create one and add books from their details.',
    repetido: 'You already have a collection with that name.',
    sinNombre: 'Give it a name.',
    verToda: 'Show the whole library',
    cargando: 'Loading'
  },
  importar: {
    elegirCarpeta: 'Choose folder',
    elegirArchivos: 'Choose documents',
    ruta: 'Path',
    ayuda: 'The full address of a file or a folder.',
    ayudaSinElegir:
      'The full address of a file or a folder. You can also drop files onto the window.',
    documentosAyuda: 'EPUB, PDF or CBZ. You can also drop them onto the window.',
    copiar: 'Copy into the library',
    copiarAyuda: 'Without copying, the document stays where it is and is only registered.',
    importar: 'Add books',
    trabajando: 'Importing',
    resultado: 'Result',
    nuevos: 'new',
    yaEstaban: 'already there',
    rechazados: 'rejected',
    revisados: 'checked',
    cancelar: 'Cancel',
    enMarcha: 'Importing. You can keep using the application.',
    de: 'of',
    cancelada: 'Import cancelled.',
    quedoAMedias:
      'An import was left unfinished. Continuing it duplicates nothing: what already went in is recognised and skipped.',
    continuar: 'Continue',
    descartar: 'Dismiss',
    ultimaImportacion: 'In the last import',
    seListanLosPrimeros: 'showing the first'
  },
  consulta: {
    consultando: 'Looking up',
    sinResultados: 'No results for this query.',
    sinProveedores: 'No lookup providers are available.',
    fallo: 'The lookup failed.',
    otraPalabra: 'Another word from the paragraph',
    permitir: 'Allow this lookup',
    irAAjustes: 'Open settings',
    seEnvia: 'What will be sent:',
    seEnviaDesconocido: 'the text you select',
    omitidos: 'Left out',
    'omitido-languageUnsupported': "Does not cover this document's language.",
    'omitido-networkDisabled': 'Offline mode is on, so nothing went out.',
    'omitido-networkNotAllowed': 'This destination is not authorised yet.',
    'omitido-failed': 'Did not answer.',
    'clase-dictionary': 'Definition',
    'clase-encyclopedia': 'Encyclopedia',
    'clase-translation': 'Translation'
  },
  voz: {
    controles: 'Read aloud',
    leer: 'Read aloud',
    pausar: 'Pause',
    parar: 'Stop',
    velocidad: 'Speed',
    voz: 'Voice',
    aqui: 'The voice is generated on this computer and nothing leaves it.',
    elegirOrigen: 'Where the voice comes from',
    'sin-locutores':
      'No announcer has been downloaded. Choose one in Settings, under Voice: you can listen to them first.',
    local: 'The voice is the system one and nothing leaves this device.',
    remota:
      'The text of each paragraph leaves this device for the service you configured. You can change it in Settings.',
    vieneDe: 'The narration comes from',
    loPermitiste: 'You authorised it in Settings.',
    servicioSinNombre: 'a service you configured',
    pausarReiniciando: 'Pause',
    'sin-sintesis': 'This system has no speech synthesis, so reading aloud is not possible here.',
    'sin-sintetizador':
      'The system speech synthesiser is missing. Install it with your package manager: on Arch and derivatives, sudo pacman -S speech-dispatcher espeak-ng; on Debian and Ubuntu, sudo apt install speech-dispatcher espeak-ng; on Fedora, sudo dnf install speech-dispatcher espeak-ng. Then reopen the application.',
    'sin-voces': 'No voice is installed on this system. Install one and open this panel again.',
    'sin-recursos': 'This machine does not have enough resources for this voice.',
    lentaEnVivo:
      'This machine says each paragraph more slowly than it lasts, so live narration will stutter',
    factorMedido: 'measured factor:',
    lentaRecomendado: 'What we recommend here is preparing the chapter before listening.',
    'sin-servicio':
      'You chose a voice from a service and have not said which one yet. Configure it in Settings, under Voice.',
    sinSintesis: 'Reading aloud is not possible on this system.'
  },
  autor: {
    autorRotulo: 'Author',
    autorLeyendo: 'Reading',
    autorTerminados: 'Finished',
    autorAvance: '{leidos} of {total} books finished',
    autorVerLista: 'View in list',
    autorMasLibros: 'Showing {n} of {total}. The list has them all, with sorting and filters.',
    autorUnoSuyo: '1 of their books',
    autorVariosSuyos: '{n} of their books'
  }
};

const pt: typeof es = {
  barraLectura: {
    region: 'Barra de leitura',
    volverAlLector: 'Voltar ao leitor',
    continuarLectura: 'Continuar leitura',
    dondeEstoy: 'Onde estou? e índice',
    estudio: 'Abrir estudo',
    marcadorRapido: 'Guardar marcador',
    audiolibros: 'Preparador de audiolivros',
    reproducirVoz: 'Ler em voz alta',
    pausarVoz: 'Pausar leitura em voz alta',
    fragmentoAnterior: 'Segmento anterior',
    fragmentoSiguiente: 'Segmento seguinte',
    velocidadVoz: 'Velocidade da voz',
    progreso: 'Progresso de leitura',
    cerrarLibro: 'Fechar o livro',
    salirInmersion: 'Sair de ecrã inteiro',
    lenguajeVisual: 'Linguagem de design',
    lenguajeVisualAyuda: 'Altera a geometria e a elevação sem mudar as cores do tema.',
    tipografiaInterfaz: 'Tipografia',
    tipografiaInterfazAyuda: 'Todas as famílias tipográficas viajam dentro da aplicação.',
    catalogoTemas: 'Seleção de 100 temas',
    catalogoTemasAyuda: 'Temas próprios do NB Books, do resto da suíte e estilos pessoais.',
    buscarTema: 'Filtrar temas por nome',
    grupoBooks: 'NB Books',
    grupoSuite: 'Suíte NB digital',
    grupoPersonal: 'Estilos pessoais'
  },
  libro: {
    distribucion: 'Disposição de leitura',
    paginaCentrada: 'Página centralizada',
    anchoCompleto: 'Largura completa',
    unidadCaracteres: ' caracteres',
    familia: 'Tipografia',
    sistema: 'A do sistema',
    serif: 'Com serifas',
    'sans-serif': 'Sem serifas',
    cuerpo: 'Tamanho da letra',
    interlineado: 'Entrelinha',
    margen: 'Margens',
    ancho: 'Largura da linha',
    alineacion: 'Alinhamento do texto',
    'alineacion-izquierda': 'À esquerda',
    'alineacion-centro': 'Ao centro',
    'alineacion-derecha': 'À direita',
    'alineacion-justificado': 'Justificado',
    paginado: 'Virar páginas em vez de deslocar'
  },
  modosDeLectura: {
    dia: 'Dia',
    sepia: 'Sépia',
    nocturno: 'Noturno',
    altoContraste: 'Alto contraste',
    papelMonocromo: 'Papel monocromático',
    papelAtenuado: 'Papel atenuado'
  },
  colecciones: {
    anadirObras: 'Adicionar obras',
    titulo: 'Coleções',
    nueva: 'Nova coleção',
    nombre: 'Nome da coleção',
    crear: 'Criar',
    cancelar: 'Cancelar',
    renombrar: 'Renomear',
    guardar: 'Salvar',
    borrar: 'Excluir',
    borrarPregunta: 'Excluir esta coleção? Os livros continuam na biblioteca.',
    vacio: 'Você ainda não tem coleções. Crie uma e adicione livros pela ficha.',
    repetido: 'Você já tem uma coleção com esse nome.',
    sinNombre: 'Dê um nome.',
    verToda: 'Ver toda a biblioteca',
    cargando: 'Carregando'
  },
  importar: {
    elegirCarpeta: 'Escolher pasta',
    elegirArchivos: 'Escolher documentos',
    ruta: 'Caminho',
    ayuda: 'O endereço completo de um arquivo ou de uma pasta.',
    ayudaSinElegir:
      'O endereço completo de um arquivo ou de uma pasta. Também pode soltar arquivos sobre a janela.',
    documentosAyuda: 'EPUB, PDF ou CBZ. Também pode soltá-los sobre a janela.',
    copiar: 'Copiar para a biblioteca',
    copiarAyuda: 'Sem copiar, o documento fica onde está e apenas se regista.',
    importar: 'Adicionar livros',
    trabajando: 'A importar',
    resultado: 'Resultado',
    nuevos: 'novos',
    yaEstaban: 'já estavam',
    rechazados: 'rejeitados',
    revisados: 'revistos',
    cancelar: 'Cancelar',
    enMarcha: 'A importar. Pode continuar a usar a aplicação.',
    de: 'de',
    cancelada: 'Importação cancelada.',
    quedoAMedias:
      'Ficou uma importação pela metade. Continuá-la não duplica nada: o que já entrou é reconhecido e ignorado.',
    continuar: 'Continuar',
    descartar: 'Descartar',
    ultimaImportacion: 'Na última importação',
    seListanLosPrimeros: 'mostram-se os primeiros'
  },
  consulta: {
    consultando: 'A consultar',
    sinResultados: 'Não há resultados para esta consulta.',
    sinProveedores: 'Não há fornecedores de consulta disponíveis.',
    fallo: 'Não foi possível consultar.',
    otraPalabra: 'Outra palavra do parágrafo',
    permitir: 'Autorizar esta consulta',
    irAAjustes: 'Abrir definições',
    seEnvia: 'Será enviado:',
    seEnviaDesconocido: 'o texto que selecionares',
    omitidos: 'Ficaram de fora',
    'omitido-languageUnsupported': 'Não cobre o idioma deste documento.',
    'omitido-networkDisabled': 'O modo sem rede está ligado, por isso nada saiu.',
    'omitido-networkNotAllowed': 'É preciso autorizar este destino.',
    'omitido-failed': 'Não respondeu.',
    'clase-dictionary': 'Definição',
    'clase-encyclopedia': 'Enciclopédia',
    'clase-translation': 'Tradução'
  },
  voz: {
    controles: 'Leitura em voz alta',
    leer: 'Ler em voz alta',
    pausar: 'Pausar',
    parar: 'Parar',
    velocidad: 'Velocidade',
    voz: 'Voz',
    aqui: 'A voz é gerada neste computador e nada sai dele.',
    elegirOrigen: 'De onde vem a voz',
    'sin-locutores':
      'Nenhum locutor foi baixado. Escolhe um em Ajustes, em Voz: podes ouvi-los antes.',
    local: 'A voz é a do sistema e nada sai deste equipamento.',
    remota:
      'O texto de cada parágrafo sai deste equipamento para o serviço que configurou. Altera-se em Definições.',
    vieneDe: 'A narração vem de',
    loPermitiste: 'Autorizou-o nas Definições.',
    servicioSinNombre: 'um serviço configurado por si',
    pausarReiniciando: 'Pausar',
    'sin-sintesis':
      'Este sistema não traz síntese de voz, por isso não é possível ler em voz alta aqui.',
    'sin-sintetizador':
      'Falta o sintetizador do sistema. Instala-se com o gestor de pacotes: em Arch e derivadas, sudo pacman -S speech-dispatcher espeak-ng; em Debian e Ubuntu, sudo apt install speech-dispatcher espeak-ng; em Fedora, sudo dnf install speech-dispatcher espeak-ng. Depois é preciso reabrir a aplicação.',
    'sin-voces':
      'Não há nenhuma voz instalada no sistema. Instale uma e volte a abrir este painel.',
    'sin-recursos': 'Este equipamento não tem recursos suficientes para esta voz.',
    lentaEnVivo:
      'Este equipamento diz cada parágrafo mais devagar do que ele dura, por isso ao vivo vai cortar',
    factorMedido: 'fator medido:',
    lentaRecomendado: 'O recomendado aqui é preparar o capítulo antes de ouvir.',
    'sin-servicio':
      'Escolheu uma voz de um serviço e ainda não disse qual. Configura-se em Definições, em Voz.',
    sinSintesis: 'Não é possível ler em voz alta neste sistema.'
  },
  autor: {
    autorRotulo: 'Autor',
    autorLeyendo: 'Lendo',
    autorTerminados: 'Concluídos',
    autorAvance: '{leidos} de {total} livros concluídos',
    autorVerLista: 'Ver na lista',
    autorMasLibros: 'Mostrando {n} de {total}. A lista tem todos, com ordem e filtros.',
    autorUnoSuyo: '1 livro do autor',
    autorVariosSuyos: '{n} livros do autor'
  }
};

export const TEXTOS_DE_PANELES: Record<Idioma, typeof es> = { es, en, pt };
