/**
 * Catálogo maestro de iconos de NB Books (unificado con la suite NB Digital).
 *
 * Rejilla de 24, área segura 2..22, trazo 1,5 sin relleno y sin color propio.
 * La lista cerrada impide introducir emojis, letras sueltas o SVG sin revisar.
 * Contrato: `docs/design/icons.md`.
 */

/** Nombre de un icono del catálogo. */
export type NombreDeIcono = keyof typeof ICONOS;

/** Los trazos de cada icono, en una rejilla de 24 por 24. */
export const ICONOS = {
  aCiegas:
    '<path d="M3.5 12s3-5.5 8.5-5.5 8.5 5.5 8.5 5.5-3 5.5-8.5 5.5S3.5 12 3.5 12Z"/><path d="m4.5 4.5 15 15"/>',
  abajo: '<path d="m5.5 8.75 6.5 6.5 6.5-6.5"/>',
  accesibilidad:
    '<circle cx="12" cy="4.75" r="1.75"/><path d="M4.5 9.25h15"/><path d="M12 9.25v5.5M12 14.75 8.75 20.5M12 14.75l3.25 5.75"/>',
  adelante: '<path d="M3.5 12h17"/><path d="m14 5.5 6.5 6.5-6.5 6.5"/>',
  advertencia: '<path d="M12 3.5 20.75 20.5H3.25z"/><path d="M12 10v4.25M12 17.5h.01"/>',
  ajustes:
    '<circle cx="12" cy="12" r="3.25"/><path d="M12 2.5v2.25M12 19.25v2.25M21.5 12h-2.25M4.75 12H2.5M18.72 5.28l-1.6 1.6M6.88 17.12l-1.6 1.6M18.72 18.72l-1.6-1.6M6.88 6.88l-1.6-1.6"/>',
  album: '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="12" r="2.5"/>',
  aleatorio:
    '<path d="M3.5 7h3.25c4.5 0 6 10 10.5 10h3.25"/><path d="M3.5 17h3.25c1.6 0 2.8-1.3 3.75-3M13.5 10c.95-1.7 2.15-3 3.75-3h3.25"/><path d="m18 4.5 2.5 2.5-2.5 2.5M18 14.5l2.5 2.5-2.5 2.5"/>',
  almacenamiento:
    '<ellipse cx="12" cy="6.25" rx="7.5" ry="2.75"/><path d="M4.5 6.25v11.5c0 1.52 3.36 2.75 7.5 2.75s7.5-1.23 7.5-2.75V6.25"/><path d="M4.5 12c0 1.52 3.36 2.75 7.5 2.75s7.5-1.23 7.5-2.75"/>',
  anclar: '<path d="M9 3.5h6l-1 5.5 3.5 3.25V13.5h-11v-1.25L10 9z"/><path d="M12 13.5v7"/>',
  anotaciones: '<path d="M3.5 5.5h17v10h-9.5l-4.5 4v-4h-3z"/><path d="M8 10.5h8"/>',
  anterior: '<path d="M6 5v14"/><path d="M18.5 5.5 9 12l9.5 6.5z"/>',
  apariencia: '<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5v17"/>',
  arriba: '<path d="m5.5 15.25 6.5-6.5 6.5 6.5"/>',
  artista:
    '<circle cx="12" cy="8" r="3.75"/><path d="M4.75 20.5c0-3.75 3.25-6.25 7.25-6.25s7.25 2.5 7.25 6.25"/>',
  atras: '<path d="M20.5 12H3.5"/><path d="m10 5.5-6.5 6.5 6.5 6.5"/>',
  auriculares:
    '<path d="M4 15v-2.5a8 8 0 0 1 16 0V15"/><rect x="3.5" y="14" width="4" height="6.5" rx="1.5"/><rect x="16.5" y="14" width="4" height="6.5" rx="1.5"/>',
  autor:
    '<circle cx="12" cy="8" r="3.75"/><path d="M4.75 20.5c0-3.75 3.25-6.25 7.25-6.25s7.25 2.5 7.25 6.25"/>',
  biblioteca:
    '<path d="M3.5 4.5h4.25v15H3.5zM9.75 4.5H14v15H9.75z"/><path d="m16.15 5.6 3.7 1.05-3.4 12.85-3.7-1.05z"/>',
  borrar:
    '<path d="M3.5 6.5h17M9.5 6.5V4.5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v2"/><path d="m6 6.5 1.1 13.1a1.5 1.5 0 0 0 1.5 1.4h6.8a1.5 1.5 0 0 0 1.5-1.4L18 6.5"/><path d="M10.25 10.5v6.25M13.75 10.5v6.25"/>',
  buscar: '<circle cx="10.75" cy="10.75" r="6.75"/><path d="m15.55 15.55 4.95 4.95"/>',
  cambiarMitad:
    '<rect x="3.5" y="4.5" width="17" height="15" rx="2"/><path d="M12 4.5v15"/><path d="m15.25 9.5 2.5 2.5-2.5 2.5"/>',
  cancion: '<circle cx="8" cy="17.5" r="2.75"/><path d="M10.75 17.5V4.5l8 2v3l-8-2"/>',
  candado:
    '<rect x="5.5" y="10" width="13" height="10.5" rx="1.5"/><path d="M8 10V7.5a4 4 0 0 1 8 0V10"/>',
  cargando: '<path d="M12 3.5a8.5 8.5 0 1 1-6.01 2.49"/>',
  carpeta:
    '<path d="M3.5 6.5A1.5 1.5 0 0 1 5 5h4.25l2 2.5H19A1.5 1.5 0 0 1 20.5 9v9a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 18z"/>',
  cerrar: '<path d="m6.5 6.5 11 11M17.5 6.5l-11 11"/>',
  cola: '<path d="M3.5 6h13M3.5 10.5h13M3.5 15h7"/><path d="m14.5 13.5 6 3.5-6 3.5z"/>',
  comprobado: '<path d="m3.5 12.5 5.5 5.5L20.5 6.5"/>',
  contraer:
    '<path d="M8.5 3.5v5h-5M15.5 3.5v5h5M15.5 20.5v-5h5M8.5 20.5v-5h-5"/><path d="m3.5 3.5 5 5M20.5 3.5l-5 5M20.5 20.5l-5-5M3.5 20.5l5-5"/>',
  contraerBarra:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M9 3.5v17m7-12-3.5 3.5 3.5 3.5"/>',
  copiar:
    '<rect x="8.5" y="8.5" width="11" height="11" rx="2"/><path d="M15.5 8.5V6.5a2 2 0 0 0-2-2h-7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h2"/>',
  correcto: '<circle cx="12" cy="12" r="8.5"/><path d="m8 12.25 2.75 2.75L16 9.5"/>',
  cuadricula:
    '<rect x="3.5" y="3.5" width="7.5" height="7.5" rx="1.5"/><rect x="13" y="3.5" width="7.5" height="7.5" rx="1.5"/><rect x="3.5" y="13" width="7.5" height="7.5" rx="1.5"/><rect x="13" y="13" width="7.5" height="7.5" rx="1.5"/>',
  cuadriculaGrande:
    '<rect x="3.5" y="3.5" width="17" height="7.5" rx="1.5"/><rect x="3.5" y="13" width="17" height="7.5" rx="1.5"/>',
  cuadriculaPequena:
    '<rect x="3.5" y="3.5" width="4" height="4" rx="1"/><rect x="10" y="3.5" width="4" height="4" rx="1"/><rect x="16.5" y="3.5" width="4" height="4" rx="1"/><rect x="3.5" y="10" width="4" height="4" rx="1"/><rect x="10" y="10" width="4" height="4" rx="1"/><rect x="16.5" y="10" width="4" height="4" rx="1"/><rect x="3.5" y="16.5" width="4" height="4" rx="1"/><rect x="10" y="16.5" width="4" height="4" rx="1"/><rect x="16.5" y="16.5" width="4" height="4" rx="1"/>',
  cuenta:
    '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="9.75" r="3"/><path d="M6.4 19.25a6.5 6.5 0 0 1 11.2 0"/>',
  degradado: '<circle cx="12" cy="12" r="8.5"/><path d="M8 12h8"/>',
  derecha: '<path d="m8.75 5.5 6.5 6.5-6.5 6.5"/>',
  descargar:
    '<path d="M12 3.5v12"/><path d="m6.75 10.25 5.25 5.25 5.25-5.25"/><path d="M4.5 20.5h15"/>',
  descubrir: '<circle cx="12" cy="12" r="8.5"/><path d="m15.4 8.6-2.1 4.7-4.7 2.1 2.1-4.7z"/>',
  diccionario:
    '<path d="M5.5 5.5A2 2 0 0 1 7.5 3.5h13v14h-13a2 2 0 0 0-2 2z"/><path d="M9.5 8h6.5M9.5 11.5h4.5"/>',
  dj: '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="12" r="3"/><path d="M12 12h.01"/><path d="M17.5 6.5 14.25 9.75"/>',
  duplicado:
    '<rect x="3.5" y="3.5" width="12" height="12" rx="2"/><path d="M8.5 20.5h10a2 2 0 0 0 2-2v-10"/>',
  ecualizador: '<path d="M6 3.5v17M12 3.5v17M18 3.5v17"/><path d="M4 14.5h4M10 8.5h4M16 12.5h4"/>',
  editar:
    '<path d="M4.5 19.5h3.25l9.75-9.75-3.25-3.25L4.5 16.25z"/><path d="m14.25 6.5 3.25 3.25"/><path d="m16.75 4 3.25 3.25-2.5 2.5"/>',
  enlace:
    '<path d="M10 14.25a4.5 4.5 0 0 0 6.4 0l2.9-2.9a4.5 4.5 0 0 0-6.4-6.4L11.4 6.45"/><path d="M14 9.75a4.5 4.5 0 0 0-6.4 0l-2.9 2.9a4.5 4.5 0 0 0 6.4 6.4l1.5-1.5"/>',
  equipo: '<rect x="3.5" y="4.5" width="17" height="12" rx="1.5"/><path d="M12 16.5v4m-4 0h8"/>',
  error: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5v5.25M12 16h.01"/>',
  estanteria:
    '<path d="M3.5 20.5h17"/><path d="M6 20.5v-9h3.25v9M12 20.5v-13h3.25v13M17.75 20.5v-6h2.75v6"/>',
  estudio:
    '<path d="M5.5 3.5h8l5 5v12h-13z"/><path d="M13.5 3.5v5h5"/><path d="M8.5 13.5h7M8.5 17h4.5"/>',
  expandir:
    '<path d="M9.5 3.5h-6v6M14.5 3.5h6v6M14.5 20.5h6v-6M9.5 20.5h-6v-6"/><path d="m3.5 3.5 5 5M20.5 3.5l-5 5M20.5 20.5l-5-5M3.5 20.5l5-5"/>',
  expandirBarra:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M9 3.5v17m4-12 3.5 3.5-3.5 3.5"/>',
  exportar:
    '<path d="M12 14V3.5M8 7.25l4-3.75 4 3.75"/><path d="M3.5 16.5v2.5a1.5 1.5 0 0 0 1.5 1.5h14a1.5 1.5 0 0 0 1.5-1.5v-2.5"/>',
  extenderAbajo: '<path d="M4.5 20.5h15"/><path d="m5.5 6.75 6.5 6.5 6.5-6.5"/>',
  extenderArriba: '<path d="M4.5 3.5h15"/><path d="m5.5 17.25 6.5-6.5 6.5 6.5"/>',
  extensiones:
    '<rect x="3.5" y="3.5" width="7.5" height="7.5" rx="1.5"/><rect x="13" y="13" width="7.5" height="7.5" rx="1.5"/><path d="M13 7.25h7.5M7.25 13v7.5"/>',
  externo:
    '<path d="M14 3.5h6.5V10m0-6.5-10 10M10 3.5H5A1.5 1.5 0 0 0 3.5 5v14A1.5 1.5 0 0 0 5 20.5h14a1.5 1.5 0 0 0 1.5-1.5v-5"/>',
  favorito:
    '<path d="M12 19.5S3.5 14.6 3.5 8.9A4.4 4.4 0 0 1 12 7.1a4.4 4.4 0 0 1 8.5 1.8c0 5.7-8.5 10.6-8.5 10.6Z"/>',
  filtrar: '<path d="M3.5 4.5h17l-6.75 8v6.25l-3.5-2.25V12.5z"/>',
  fondoSonoro:
    '<path d="M4 12h1.5"/><path d="M8 8.5v7"/><path d="M12 5.5v13"/><path d="M16 8.5v7"/><path d="M19.5 10.5v3"/>',
  ia: '<rect x="7" y="7" width="10" height="10" rx="2"/><path d="M10 3.5V7M14 3.5V7M10 17v3.5M14 17v3.5M3.5 10H7M3.5 14H7M17 10h3.5M17 14h3.5"/>',
  idioma:
    '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17"/><path d="M12 3.5c2.4 2.6 3.7 5.4 3.7 8.5s-1.3 5.9-3.7 8.5c-2.4-2.6-3.7-5.4-3.7-8.5s1.3-5.9 3.7-8.5Z"/>',
  importar:
    '<path d="M12 3.5v10.5M8 10.25l4 4 4-4"/><path d="M3.5 16.5v2.5a1.5 1.5 0 0 0 1.5 1.5h14a1.5 1.5 0 0 0 1.5-1.5v-2.5"/>',
  indice: '<path d="M3.5 6.5h17M7 12h13.5M7 17.5h13.5"/>',
  informacion: '<circle cx="12" cy="12" r="8.5"/><path d="M12 11.25v5.25M12 8h.01"/>',
  inicio:
    '<path d="M3.5 11.2 12 4l8.5 7.2"/><path d="M5.75 9.9V19a1.5 1.5 0 0 0 1.5 1.5h9.5a1.5 1.5 0 0 0 1.5-1.5V9.9"/><path d="M9.75 20.5v-5.75h4.5v5.75"/>',
  inmersion: '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M8 12h8"/>',
  izquierda: '<path d="m15.25 5.5-6.5 6.5 6.5 6.5"/>',
  luna: '<path d="M20 14.25A8.25 8.25 0 0 1 9.75 4a8.25 8.25 0 1 0 10.25 10.25Z"/>',
  lector:
    '<path d="M12 6.6C10.1 4.9 7.3 4.5 3.5 4.5v13c3.8 0 6.6.4 8.5 2.1 1.9-1.7 4.7-2.1 8.5-2.1v-13c-3.8 0-6.6.4-8.5 2.1Z"/><path d="M12 6.6v13"/>',
  letras: '<path d="M4.5 4.5h15v11h-9.5l-4.5 4v-4h-1z"/><path d="M8 8.5h8M8 11.5h5"/>',
  lista:
    '<path d="M8.5 6.5h12M8.5 12h12M8.5 17.5h12"/><path d="M3.5 6.5h1.25M3.5 12h1.25M3.5 17.5h1.25"/>',
  marcador: '<path d="M6.5 3.5h11v17l-5.5-4.5-5.5 4.5z"/>',
  mas: '<path d="M12 3.5v17M3.5 12h17"/>',
  masHorizontal:
    '<circle cx="12" cy="12" r="1.5"/><circle cx="5" cy="12" r="1.5"/><circle cx="19" cy="12" r="1.5"/>',
  materia:
    '<path d="M20 12.5 12.5 20a1.5 1.5 0 0 1-2.1 0l-6.9-6.9V4.5a1 1 0 0 1 1-1h8.6l6.9 6.9a1.5 1.5 0 0 1 0 2.1Z"/><circle cx="8.25" cy="8.25" r="1.25"/>',
  menu: '<path d="M3.5 7h17M3.5 12h17M3.5 17h17"/>',
  metas:
    '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="12" r="4.5"/><path d="M12 11.75h.01"/>',
  microfono:
    '<rect x="9" y="3" width="6" height="10.5" rx="3"/><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0"/><path d="M12 18v3"/>',
  minirreproductor:
    '<rect x="3.5" y="4.5" width="17" height="15" rx="2"/><rect x="11.5" y="12.5" width="6.5" height="4.5" rx="1"/>',
  modoLectura:
    '<circle cx="6.5" cy="14.5" r="3.75"/><circle cx="17.5" cy="14.5" r="3.75"/><path d="M10.25 14.5h3.5"/><path d="M2.75 14.5V10l2.25-3.5M21.25 14.5V10L19 6.5"/>',
  mosaico:
    '<rect x="3.5" y="3.5" width="4.5" height="4.5" rx="1"/><rect x="9.75" y="3.5" width="4.5" height="4.5" rx="1"/><rect x="16" y="3.5" width="4.5" height="4.5" rx="1"/><rect x="3.5" y="9.75" width="4.5" height="4.5" rx="1"/><rect x="9.75" y="9.75" width="4.5" height="4.5" rx="1"/><rect x="16" y="9.75" width="4.5" height="4.5" rx="1"/><rect x="3.5" y="16" width="4.5" height="4.5" rx="1"/><rect x="9.75" y="16" width="4.5" height="4.5" rx="1"/><rect x="16" y="16" width="4.5" height="4.5" rx="1"/>',
  noDisponible: '<circle cx="12" cy="12" r="8.5"/><path d="m6 6 12 12"/>',
  mundo:
    '<circle cx="12" cy="5.75" r="2.25"/><circle cx="5.75" cy="17.25" r="2.25"/><circle cx="18.25" cy="17.25" r="2.25"/><path d="m10.9 7.75-4.05 7.5M13.1 7.75l4.05 7.5M8 17.25h8"/>',
  nota: '<path d="M4.5 4.5h15v9.75l-5.25 5.25H4.5z"/><path d="M19.5 14.25h-5.25v5.25"/><path d="M8.5 9.5h7"/>',
  ordenar:
    '<path d="M6.5 3.5v17M3.5 17.5 6.5 20.5l3-3"/><path d="M13 6.5h7.5M13 12h5.5M13 17.5h3.5"/>',
  ordenarAscendente:
    '<path d="M6.5 20.5v-17M3.5 6.5 6.5 3.5l3 3"/><path d="M13 6.5h3.5M13 12h5.5M13 17.5h7.5"/>',
  pantallaCompleta: '<path d="M3.5 8.5v-5h5M20.5 8.5v-5h-5M3.5 15.5v5h5M20.5 15.5v5h-5"/>',
  pausa: '<path d="M9 4.5v15M15 4.5v15"/>',
  plan: '<rect x="3.5" y="5" width="17" height="15.5" rx="2"/><path d="M8 3.5v3M16 3.5v3M3.5 10.25h17"/>',
  playlists:
    '<path d="M3.5 6h11M3.5 10.5h11M3.5 15h6.5"/><circle cx="16.5" cy="17" r="2.25"/><path d="M18.75 17V7.5l2 .75"/>',
  porRevisar: '<path d="M4.5 4.5h15v11h-5l-2.5 3-2.5-3h-5z"/><path d="M12 7.75v3.5M12 13.25h.01"/>',
  portadaAusente:
    '<rect x="3.5" y="4.5" width="17" height="15" rx="2"/><path d="m3.5 16.25 4.75-4.75 3.5 3.5 3-3 5.75 5.75"/><circle cx="9" cy="9" r="1.5"/>',
  privacidad:
    '<path d="M12 3.5 5 6.25v6.15c0 4.2 2.9 7.35 7 8.6 4.1-1.25 7-4.4 7-8.6V6.25z"/><path d="m9.25 12.25 2 2 3.5-3.75"/>',
  progreso:
    '<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5a8.5 8.5 0 0 1 8.5 8.5"/><path d="M12 7.5V12l3 2"/>',
  qr: '<path d="M3.5 3.5h6v6h-6zm11 0h6v6h-6zm-11 11h6v6h-6zm10-1h3v3h-3zm6 0h1v3m-7 3v1h3m3-1h1v1h-1z"/><path d="M6.5 6.5h.01m11 0h.01m-11 11h.01"/>',
  red: '<path d="M12 18.75h.01"/><path d="M8.5 15.5a5 5 0 0 1 7 0"/><path d="M5.25 11.75a10 10 0 0 1 13.5 0"/>',
  reintentar: '<path d="M20.5 12a8.5 8.5 0 1 1-2.9-6.4"/><path d="M20.5 3.5v5.25h-5.25"/>',
  reloj: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>',
  repetir:
    '<path d="M4.5 11V9a2 2 0 0 1 2-2h13"/><path d="m17 4.5 2.5 2.5L17 9.5"/><path d="M19.5 13v2a2 2 0 0 1-2 2h-13"/><path d="m7 19.5-2.5-2.5L7 14.5"/>',
  repetirUna:
    '<path d="M4.5 11V9a2 2 0 0 1 2-2h13"/><path d="m17 4.5 2.5 2.5L17 9.5"/><path d="M19.5 13v2a2 2 0 0 1-2 2h-13"/><path d="m7 19.5-2.5-2.5L7 14.5"/><path d="M11.25 10.75 12.5 10v4"/>',
  reproducir: '<path d="M7.5 4.75 19.5 12l-12 7.25z"/>',
  resaltar:
    '<path d="m5 18.5 2.25-4.75 7.25-7.25 4.5 4.5-7.25 7.25z"/><path d="M14.5 6.5 19 11"/><path d="M3.5 21.5h17"/>',
  retroenlace: '<path d="M20.5 12H8.5"/><path d="m14 6.5-5.5 5.5 5.5 5.5"/><path d="M3.5 4.5v15"/>',
  retroceder: '<path d="M4.5 4.5v4.75h4.75"/><path d="M4.9 9.25A8 8 0 1 1 4 13"/>',
  saltar: '<path d="M19.5 4.5v4.75h-4.75"/><path d="M19.1 9.25A8 8 0 1 0 20 13"/>',
  salirPantallaCompleta: '<path d="M8.5 3.5v5h-5M15.5 3.5v5h5M8.5 20.5v-5h-5M15.5 20.5v-5h5"/>',
  serie:
    '<rect x="3.5" y="5.5" width="9" height="13" rx="1.5"/><path d="M15.25 7.5v9M18.75 9.25v5.5"/>',
  siguiente: '<path d="M18 5v14"/><path d="M5.5 5.5 15 12l-9.5 6.5z"/>',
  silencio: '<path d="M3.5 9.5h3.5L12 5v14l-5-4.5H3.5z"/><path d="m15.5 9.5 5 5M20.5 9.5l-5 5"/>',
  sinConexion:
    '<path d="m3.5 3.5 17 17"/><path d="M8.5 15.5a5 5 0 0 1 6.15-.6"/><path d="M5.25 11.75a10 10 0 0 1 3.6-2.3M18.75 11.75a10 10 0 0 0-6.2-2.65"/><path d="M12 18.75h.01"/>',
  sol: '<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2m0 15v2M2.5 12h2m15 0h2M5.3 5.3l1.4 1.4m10.6 10.6 1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4"/>',
  subrayar: '<path d="M7.5 5.5h9M7.5 10h9M7.5 14.5h5"/><path d="M4.5 19.5h15"/>',
  tablero:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M7.75 7.5v8M12 7.5v4.5M16.25 7.5v10"/>',
  teclado:
    '<rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="M7 9h.01M12 9h.01M17 9h.01M7 12h.01M12 12h.01M17 12h.01M8 15h8"/>',
  telefono: '<rect x="6.5" y="2.5" width="11" height="19" rx="2"/><path d="M11 18.5h2"/>',
  tipografia:
    '<path d="M3.5 19 8.75 5.5 14 19M5.6 14.75h6.3"/><path d="M16.5 10.5h4M18.5 10.5V19"/>',
  trazoLibre: '<path d="M3.5 15.5c3-6 5.5 4.5 8.5 0s4.5-7 8-2.5"/>',
  tuMusica: '<circle cx="12" cy="8.5" r="3.5"/><path d="M5 20.5a7 7 0 0 1 14 0"/>',
  vistaDividida: '<rect x="3.5" y="4.5" width="17" height="15" rx="2"/><path d="M12 4.5v15"/>',
  vocabulario:
    '<rect x="3.5" y="4.5" width="13.5" height="11" rx="2"/><path d="M20.5 8v9.5a2 2 0 0 1-2 2H7"/><path d="M7.5 12.75 10 7.75l2.5 5M8.4 11.2h3.2"/>',
  volumen:
    '<path d="M3.5 9.5h3.5L12 5v14l-5-4.5H3.5z"/><path d="M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11"/>',
  voz: '<rect x="9" y="3" width="6" height="10.5" rx="3"/><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0"/><path d="M12 18v3"/>'
} as const satisfies Record<string, string>;

/** Cuántos iconos tiene el catálogo. Lo usa la prueba que lo compara con la documentación. */
export const CUANTOS_ICONOS = Object.keys(ICONOS).length;
