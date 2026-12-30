/** Textos de la integración con los módulos de NB Hub (tablero, copias cifradas y modelos). */

import type { Idioma } from '../diccionario';

const es = {
  titulo: 'Ecosistema NB Hub',
  descripcion:
    'NB Books comparte con NB Hub, en este equipo, tu lectura en curso para el tablero, responde a las búsquedas de la suite y añade tus repasos a la Agenda. No sale nada del equipo.',
  modulos: 'Módulos incluidos',
  moduloTablero: 'Tablero, búsqueda de la suite y Agenda',
  moduloCopias: 'Copias cifradas .nbbackup',
  moduloModelos: 'Modelos de IA compartidos',
  moduloMesh: 'Vínculo con el teléfono por NB Mesh',
  incluido: 'Incluido',
  noIncluido: 'No incluido en esta versión',
  meshEnHub:
    'El vínculo de dispositivos se hace una sola vez con el código QR de NB Hub y vale para toda la suite. NB Books Mobile sigue sincronizando con este equipo por su emparejamiento propio.',
  publicar: 'Publicar en el tablero de NB Hub',
  publicarAyuda:
    'Título y autor del libro en curso, progreso, páginas de hoy, racha, repasos pendientes y estado de las copias. Nunca el texto de tus libros ni tus notas.',
  sinCarpeta: 'Este sistema no ofrece una carpeta de datos para el tablero.',
  llaveTitulo: 'Llave Soberana',
  llaveAyuda:
    'Con la Llave Soberana de NB Hub, las copias automáticas salen cifradas como .nbbackup. Sin ella siguen siendo copias .nbbooks sin cifrar.',
  llaveDeHub: 'Clave de copias entregada por NB Hub: no hace falta escribir la frase.',
  llaveCargada: 'Llave activa: las próximas copias salen cifradas.',
  llaveCustodiada: 'Guardada en el llavero del sistema.',
  llaveNoCargada: 'Sin llave en esta sesión.',
  frase: 'Frase de la Llave Soberana',
  fraseAyuda: 'Las 12 o 24 palabras que te dio NB Hub, separadas por espacios.',
  custodiar: 'Recordarla en el llavero del sistema',
  usar: 'Usar esta llave',
  olvidar: 'Olvidar la llave',
  olvidarAviso:
    'Sin la frase no podrás abrir las copias cifradas. Comprueba que la tienes guardada fuera del equipo.',
  fraseInvalida: 'La frase no es válida. Revisa las palabras y su orden.',
  llaveroNoDisponible: 'El llavero del sistema no está disponible.',
  restaurar: 'Restaurar una copia cifrada',
  restaurarAyuda:
    'Se restaura sobre una biblioteca vacía. Necesita la llave activa con la que se creó la copia.',
  restaurada: 'Biblioteca restaurada desde la copia cifrada.',
  restaurarFallo:
    'No se pudo restaurar: la copia no es de NB Books, no coincide con la llave o la biblioteca no está vacía.',
  modelosTitulo: 'Modelos de IA de la suite',
  modelosRuta: 'Carpeta compartida',
  modelosEnUso: 'NB Books guarda aquí sus modelos.',
  modelosPropios: 'NB Books sigue usando su carpeta propia: no se pudieron mover los modelos.',
  equipo: (ram: string, nucleos: number) => `Este equipo: ${ram} de memoria, ${nucleos} núcleos`,
  nivel: { optimo: 'Recomendado', posible: 'Posible', no_recomendado: 'No recomendado' } as Record<
    string,
    string
  >,
  sugerido: 'Sugerido',
  acelerado: 'Acelerado por la gráfica',
  motivo: {
    MODEL_RAM_LOW: 'Memoria insuficiente',
    MODEL_RAM_TIGHT: 'Memoria justa',
    MODEL_NO_AVX2: 'El procesador no tiene AVX2',
    MODEL_FEW_CORES: 'Pocos núcleos',
    MODEL_CPU_ONLY: 'Solo procesador',
    MODEL_GPU_OK: 'Gráfica adecuada'
  } as Record<string, string>,
  puentesTitulo: 'Funciones con otras apps de la suite',
  puentesAyuda:
    'Todas están apagadas de fábrica y solo se pueden activar si la otra app está en este equipo. Se comparten por archivos locales; nada sale del equipo.',
  puente: {
    habitos: [
      'Meta de lectura en NB SelfCare',
      'Comparte los minutos y páginas de hoy y tu meta diaria para el hábito de lectura.'
    ],
    compras: [
      'Compras de libros en NB Capital',
      'Los libros que anotes como comprados aparecen como gasto en la categoría Libros.'
    ],
    lecturas: [
      'Lecturas de salud de NB SelfCare',
      'NB SelfCare publica sus temas de salud (sueño, nutrición, ejercicio…) y aquí ves los libros de tu biblioteca que encajan con cada uno.'
    ],
    musica: [
      'Música de lectura con NB Sound',
      'Un botón para poner o pausar la música de NB Sound mientras lees.'
    ],
    agenda: [
      'Repasos en la Agenda de NB Hub',
      'Tus tarjetas para repasar aparecen en la Agenda de Vida. Usa la publicación en el tablero.'
    ],
    vault: [
      'Documentos a NB Vault',
      'NB Vault todavía no está publicado. Se activará cuando exista.'
    ]
  } as Record<string, [string, string]>,
  noInstalada: (app: string) =>
    `${app} no está en este equipo: instálalo para activar esta función.`,
  metaMinutos: 'Meta diaria de lectura (minutos)',
  compraTitulo: 'Título del libro comprado',
  compraImporte: 'Importe',
  compraMoneda: 'Moneda (ISO, p. ej. EUR)',
  anotarCompra: 'Anotar compra',
  compraAnotada: 'Compra anotada para NB Capital.',
  compras: (n: number) => (n === 1 ? '1 compra anotada' : `${n} compras anotadas`),
  lecturasTitulo: 'Lecturas para tus temas de salud',
  lecturasVacio: 'Ningún libro de tu biblioteca encaja con este tema todavía.',
  lecturasSinTemas: 'NB SelfCare aún no ha publicado temas de salud.',
  musica: 'Poner o pausar la música de NB Sound',
  noDisponible: 'Este módulo no está incluido en esta versión de NB Books.',
  fallo: 'No se pudo completar la acción.',
  trabajando: 'Un momento…'
};

export type TextosSuite = typeof es;

const en: TextosSuite = {
  titulo: 'NB Hub ecosystem',
  descripcion:
    'On this computer, NB Books shares your current reading with NB Hub for the dashboard, answers suite-wide searches and adds your reviews to the Agenda. Nothing leaves the computer.',
  modulos: 'Included modules',
  moduloTablero: 'Dashboard, suite search and Agenda',
  moduloCopias: 'Encrypted .nbbackup backups',
  moduloModelos: 'Shared AI models',
  moduloMesh: 'Phone link through NB Mesh',
  incluido: 'Included',
  noIncluido: 'Not included in this version',
  meshEnHub:
    'Devices are linked once with the NB Hub QR code, and the link works for the whole suite. NB Books Mobile keeps syncing with this computer through its own pairing.',
  publicar: 'Publish to the NB Hub dashboard',
  publicarAyuda:
    'Title and author of the current book, progress, pages today, streak, pending reviews and backup status. Never the text of your books or your notes.',
  sinCarpeta: 'This system does not provide a data folder for the dashboard.',
  llaveTitulo: 'Sovereign Key',
  llaveAyuda:
    'With the NB Hub Sovereign Key, automatic backups are encrypted as .nbbackup. Without it they remain unencrypted .nbbooks backups.',
  llaveDeHub: 'Backup key provided by NB Hub: no need to type the phrase.',
  llaveCargada: 'Key active: the next backups will be encrypted.',
  llaveCustodiada: 'Stored in the system keychain.',
  llaveNoCargada: 'No key in this session.',
  frase: 'Sovereign Key phrase',
  fraseAyuda: 'The 12 or 24 words NB Hub gave you, separated by spaces.',
  custodiar: 'Remember it in the system keychain',
  usar: 'Use this key',
  olvidar: 'Forget the key',
  olvidarAviso:
    'Without the phrase you will not be able to open encrypted backups. Make sure it is stored outside this computer.',
  fraseInvalida: 'The phrase is not valid. Check the words and their order.',
  llaveroNoDisponible: 'The system keychain is not available.',
  restaurar: 'Restore an encrypted backup',
  restaurarAyuda:
    'It is restored onto an empty library. It needs the active key the backup was created with.',
  restaurada: 'Library restored from the encrypted backup.',
  restaurarFallo:
    'It could not be restored: the backup is not from NB Books, does not match the key, or the library is not empty.',
  modelosTitulo: 'Suite AI models',
  modelosRuta: 'Shared folder',
  modelosEnUso: 'NB Books keeps its models here.',
  modelosPropios: 'NB Books still uses its own folder: the models could not be moved.',
  equipo: (ram: string, nucleos: number) => `This computer: ${ram} of memory, ${nucleos} cores`,
  nivel: { optimo: 'Recommended', posible: 'Possible', no_recomendado: 'Not recommended' },
  sugerido: 'Suggested',
  acelerado: 'Graphics accelerated',
  motivo: {
    MODEL_RAM_LOW: 'Not enough memory',
    MODEL_RAM_TIGHT: 'Tight on memory',
    MODEL_NO_AVX2: 'The processor lacks AVX2',
    MODEL_FEW_CORES: 'Few cores',
    MODEL_CPU_ONLY: 'Processor only',
    MODEL_GPU_OK: 'Suitable graphics'
  },
  puentesTitulo: 'Features with other suite apps',
  puentesAyuda:
    'They are all off by default and can only be turned on if the other app is on this computer. They are shared through local files; nothing leaves the computer.',
  puente: {
    habitos: [
      'Reading goal in NB SelfCare',
      "Shares today's minutes and pages and your daily goal for the reading habit."
    ],
    compras: [
      'Book purchases in NB Capital',
      'Books you mark as bought appear as an expense in the Books category.'
    ],
    lecturas: [
      'Health reading from NB SelfCare',
      'NB SelfCare publishes its health topics (sleep, nutrition, exercise…) and here you see the books in your library that fit each one.'
    ],
    musica: [
      'Reading music with NB Sound',
      'A button to play or pause NB Sound music while you read.'
    ],
    agenda: [
      'Reviews in the NB Hub Agenda',
      'Your cards to review appear in the Life Agenda. It uses dashboard publishing.'
    ],
    vault: [
      'Documents to NB Vault',
      'NB Vault is not published yet. It will be enabled once it exists.'
    ]
  },
  noInstalada: (app: string) => `${app} is not on this computer: install it to turn this on.`,
  metaMinutos: 'Daily reading goal (minutes)',
  compraTitulo: 'Title of the book bought',
  compraImporte: 'Amount',
  compraMoneda: 'Currency (ISO, e.g. EUR)',
  anotarCompra: 'Record purchase',
  compraAnotada: 'Purchase recorded for NB Capital.',
  compras: (n: number) => (n === 1 ? '1 purchase recorded' : `${n} purchases recorded`),
  lecturasTitulo: 'Reading for your health topics',
  lecturasVacio: 'No book in your library fits this topic yet.',
  lecturasSinTemas: 'NB SelfCare has not published health topics yet.',
  musica: 'Play or pause NB Sound music',
  noDisponible: 'This module is not included in this version of NB Books.',
  fallo: 'The action could not be completed.',
  trabajando: 'One moment…'
};

const pt: TextosSuite = {
  titulo: 'Ecossistema NB Hub',
  descripcion:
    'Neste computador, o NB Books partilha com o NB Hub a sua leitura em curso para o painel, responde às pesquisas da suite e acrescenta as suas revisões à Agenda. Nada sai do computador.',
  modulos: 'Módulos incluídos',
  moduloTablero: 'Painel, pesquisa da suite e Agenda',
  moduloCopias: 'Cópias cifradas .nbbackup',
  moduloModelos: 'Modelos de IA partilhados',
  moduloMesh: 'Ligação ao telemóvel pelo NB Mesh',
  incluido: 'Incluído',
  noIncluido: 'Não incluído nesta versão',
  meshEnHub:
    'Os dispositivos ligam-se uma única vez com o código QR do NB Hub, e a ligação vale para toda a suite. O NB Books Mobile continua a sincronizar com este computador pelo seu emparelhamento próprio.',
  publicar: 'Publicar no painel do NB Hub',
  publicarAyuda:
    'Título e autor do livro em curso, progresso, páginas de hoje, sequência, revisões pendentes e estado das cópias. Nunca o texto dos seus livros nem as suas notas.',
  sinCarpeta: 'Este sistema não oferece uma pasta de dados para o painel.',
  llaveTitulo: 'Chave Soberana',
  llaveAyuda:
    'Com a Chave Soberana do NB Hub, as cópias automáticas saem cifradas como .nbbackup. Sem ela continuam a ser cópias .nbbooks sem cifra.',
  llaveDeHub: 'Chave de cópias entregue pelo NB Hub: não é preciso digitar a frase.',
  llaveCargada: 'Chave ativa: as próximas cópias saem cifradas.',
  llaveCustodiada: 'Guardada no porta-chaves do sistema.',
  llaveNoCargada: 'Sem chave nesta sessão.',
  frase: 'Frase da Chave Soberana',
  fraseAyuda: 'As 12 ou 24 palavras que o NB Hub lhe deu, separadas por espaços.',
  custodiar: 'Lembrá-la no porta-chaves do sistema',
  usar: 'Usar esta chave',
  olvidar: 'Esquecer a chave',
  olvidarAviso:
    'Sem a frase não poderá abrir as cópias cifradas. Confirme que a tem guardada fora do computador.',
  fraseInvalida: 'A frase não é válida. Reveja as palavras e a sua ordem.',
  llaveroNoDisponible: 'O porta-chaves do sistema não está disponível.',
  restaurar: 'Restaurar uma cópia cifrada',
  restaurarAyuda:
    'É restaurada sobre uma biblioteca vazia. Precisa da chave ativa com que a cópia foi criada.',
  restaurada: 'Biblioteca restaurada a partir da cópia cifrada.',
  restaurarFallo:
    'Não foi possível restaurar: a cópia não é do NB Books, não corresponde à chave ou a biblioteca não está vazia.',
  modelosTitulo: 'Modelos de IA da suite',
  modelosRuta: 'Pasta partilhada',
  modelosEnUso: 'O NB Books guarda aqui os seus modelos.',
  modelosPropios:
    'O NB Books continua a usar a sua pasta própria: não foi possível mover os modelos.',
  equipo: (ram: string, nucleos: number) =>
    `Este computador: ${ram} de memória, ${nucleos} núcleos`,
  nivel: { optimo: 'Recomendado', posible: 'Possível', no_recomendado: 'Não recomendado' },
  sugerido: 'Sugerido',
  acelerado: 'Acelerado pela placa gráfica',
  motivo: {
    MODEL_RAM_LOW: 'Memória insuficiente',
    MODEL_RAM_TIGHT: 'Memória justa',
    MODEL_NO_AVX2: 'O processador não tem AVX2',
    MODEL_FEW_CORES: 'Poucos núcleos',
    MODEL_CPU_ONLY: 'Só processador',
    MODEL_GPU_OK: 'Placa gráfica adequada'
  },
  puentesTitulo: 'Funções com outras apps da suite',
  puentesAyuda:
    'Estão todas desligadas de origem e só podem ser ativadas se a outra app estiver neste computador. São partilhadas por ficheiros locais; nada sai do computador.',
  puente: {
    habitos: [
      'Meta de leitura no NB SelfCare',
      'Partilha os minutos e páginas de hoje e a sua meta diária para o hábito de leitura.'
    ],
    compras: [
      'Compras de livros no NB Capital',
      'Os livros que marcar como comprados aparecem como despesa na categoria Livros.'
    ],
    lecturas: [
      'Leituras de saúde do NB SelfCare',
      'O NB SelfCare publica seus temas de saúde (sono, nutrição, exercício…) e aqui você vê os livros da sua biblioteca que combinam com cada um.'
    ],
    musica: [
      'Música de leitura com o NB Sound',
      'Um botão para tocar ou pausar a música do NB Sound enquanto lê.'
    ],
    agenda: [
      'Revisões na Agenda do NB Hub',
      'Os seus cartões para rever aparecem na Agenda de Vida. Usa a publicação no painel.'
    ],
    vault: [
      'Documentos para o NB Vault',
      'O NB Vault ainda não foi publicado. Será ativado quando existir.'
    ]
  },
  noInstalada: (app: string) =>
    `${app} não está neste computador: instale-o para ativar esta função.`,
  metaMinutos: 'Meta diária de leitura (minutos)',
  compraTitulo: 'Título do livro comprado',
  compraImporte: 'Valor',
  compraMoneda: 'Moeda (ISO, p. ex. EUR)',
  anotarCompra: 'Registar compra',
  compraAnotada: 'Compra registada para o NB Capital.',
  compras: (n: number) => (n === 1 ? '1 compra registada' : `${n} compras registadas`),
  lecturasTitulo: 'Leituras para seus temas de saúde',
  lecturasVacio: 'Nenhum livro da sua biblioteca combina com este tema ainda.',
  lecturasSinTemas: 'O NB SelfCare ainda não publicou temas de saúde.',
  musica: 'Tocar ou pausar a música do NB Sound',
  noDisponible: 'Este módulo não está incluído nesta versão do NB Books.',
  fallo: 'Não foi possível concluir a ação.',
  trabajando: 'Um momento…'
};

export const TEXTOS_SUITE: Record<Idioma, TextosSuite> = { es, en, pt };
