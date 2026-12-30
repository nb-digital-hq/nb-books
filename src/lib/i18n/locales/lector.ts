/**
 * Textos del lector que solo hacen falta con un documento abierto, en los tres
 * idiomas.
 *
 * # Por qué no están en el diccionario de cada idioma
 *
 * Por lo mismo que los de preparar audio (`audio.ts`): el diccionario español
 * entra en el paquete de arranque, que tiene un presupuesto de 250 KB
 * (`performance-budgets.md`, sección 4.11), y estos solo los usa la vista del
 * lector, que se carga al abrir el primer documento. Con ellos dentro, y con lo
 * demás, el arranque pasaba a 250,6 KB.
 *
 * El español manda: los otros dos tienen que tener sus mismas claves, y el tipo lo
 * exige.
 */

import type { Idioma } from '../diccionario';

const es = {
  controladoDesde: 'Controlado desde {nombre}',
  controladoCortar: 'Cortar',
  // Lo que el capítulo trae y no se muestra. `{lista}` lo compone la
  // vista con las clases que haya, unidas como se unen en cada idioma.
  omitido: 'Este capítulo trae {lista} que el lector no muestra.',
  omitidoAudio: 'audio',
  omitidoVideo: 'vídeo',
  omitidoEmbedded: 'contenido incrustado',
  omitidoForm: 'un formulario',
  // El mapa del libro.
  mapaTitulo: 'Mapa del libro',
  mapaCapitulos: 'Capítulos',
  mapaMarcas: 'Anotaciones',
  mapaLeido: 'leído',
  mapaAqui: 'Estás aquí',
  mapaReunidos: 'y {n} más',
  mapaSinMarcas: 'Todavía no hay anotaciones en este libro.',
  mapaAyuda: 'Las flechas recorren cada fila; Enter lleva a ese sitio.',
  mapaHighlight: 'resaltado',
  mapaHighlights: 'resaltados',
  mapaNote: 'nota',
  mapaNotes: 'notas',
  mapaBookmark: 'marcador',
  mapaBookmarks: 'marcadores',
  mapaUnderline: 'subrayado',
  mapaUnderlines: 'subrayados',
  mapaDrawing: 'trazo',
  mapaDrawings: 'trazos',
  // Ritmo de lectura. Sin presión: lo que queda, a tu ritmo, y nada más.
  ritmoMinutos: 'unos {n} min más, a tu ritmo',
  ritmoHoras: 'unas {n} h más, a tu ritmo',
  ritmoAyuda: 'Sale de las veces que lo has leído, sin cronómetro.',
  // Las anotaciones en un archivo que se lee sin NB Books.
  anotacionesMarkdown: 'Como Markdown',
  anotacionesOtrosFormatos: 'Otros formatos',
  anotacionesTexto: 'Como texto plano'
};

export const TEXTOS_DEL_LECTOR: Record<Idioma, typeof es> = {
  es,
  en: {
    controladoDesde: 'Controlled from {nombre}',
    controladoCortar: 'Stop',
    omitido: 'This chapter includes {lista} that the reader does not show.',
    omitidoAudio: 'audio',
    omitidoVideo: 'video',
    omitidoEmbedded: 'embedded content',
    omitidoForm: 'a form',
    mapaTitulo: 'Book map',
    mapaCapitulos: 'Chapters',
    mapaMarcas: 'Annotations',
    mapaLeido: 'read',
    mapaAqui: 'You are here',
    mapaReunidos: 'and {n} more',
    mapaSinMarcas: 'There are no annotations in this book yet.',
    mapaAyuda: 'The arrow keys move along each row; Enter takes you there.',
    mapaHighlight: 'highlight',
    mapaHighlights: 'highlights',
    mapaNote: 'note',
    mapaNotes: 'notes',
    mapaBookmark: 'bookmark',
    mapaBookmarks: 'bookmarks',
    mapaUnderline: 'underline',
    mapaUnderlines: 'underlines',
    mapaDrawing: 'drawing',
    mapaDrawings: 'drawings',
    ritmoMinutos: 'about {n} more min at your pace',
    ritmoHoras: 'about {n} more h at your pace',
    ritmoAyuda: 'It comes from the times you have read it, without a stopwatch.',
    anotacionesMarkdown: 'As Markdown',
    anotacionesOtrosFormatos: 'Other formats',
    anotacionesTexto: 'As plain text'
  },
  pt: {
    controladoDesde: 'Controlado a partir de {nombre}',
    controladoCortar: 'Parar',
    omitido: 'Este capítulo traz {lista} que o leitor não mostra.',
    omitidoAudio: 'áudio',
    omitidoVideo: 'vídeo',
    omitidoEmbedded: 'conteúdo incorporado',
    omitidoForm: 'um formulário',
    mapaTitulo: 'Mapa do livro',
    mapaCapitulos: 'Capítulos',
    mapaMarcas: 'Anotações',
    mapaLeido: 'lido',
    mapaAqui: 'Estás aqui',
    mapaReunidos: 'e mais {n}',
    mapaSinMarcas: 'Ainda não há anotações neste livro.',
    mapaAyuda: 'As setas percorrem cada fila; Enter leva a esse sítio.',
    mapaHighlight: 'destaque',
    mapaHighlights: 'destaques',
    mapaNote: 'nota',
    mapaNotes: 'notas',
    mapaBookmark: 'marcador',
    mapaBookmarks: 'marcadores',
    mapaUnderline: 'sublinhado',
    mapaUnderlines: 'sublinhados',
    mapaDrawing: 'traço',
    mapaDrawings: 'traços',
    ritmoMinutos: 'mais uns {n} min, ao teu ritmo',
    ritmoHoras: 'mais umas {n} h, ao teu ritmo',
    ritmoAyuda: 'Sai das vezes que o leste, sem cronómetro.',
    anotacionesMarkdown: 'Como Markdown',
    anotacionesOtrosFormatos: 'Outros formatos',
    anotacionesTexto: 'Como texto simples'
  }
};
