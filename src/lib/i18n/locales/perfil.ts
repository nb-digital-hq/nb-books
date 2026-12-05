import type { Idioma } from '../diccionario';

const es = {
  region: 'Perfil',
  identidad: 'Tu lectura',
  cambiarNombre: 'Cambiar nombre',
  nombre: 'Tu nombre',
  cambiarFoto: 'Cambiar foto de perfil',
  quitarFoto: 'Quitar foto',
  descripcion: 'Tu biblioteca y tu actividad lectora, solo en este equipo.',
  actividad: 'Tu actividad',
  documentos: 'Libros en tu biblioteca',
  enCurso: 'Lecturas en curso',
  hoy: 'Minutos leídos hoy',
  semana: 'Minutos en los últimos 7 días',
  actualizar: 'Actualizar',
  biblioteca: 'Explorar tu biblioteca',
  sinActividad: 'Tu actividad aparecerá aquí cuando empieces a leer.',
  error: 'No se pudo cargar tu actividad. Puedes seguir usando la biblioteca y el lector.'
};
export const TEXTOS_DE_PERFIL: Record<Idioma, Record<keyof typeof es, string>> = {
  es,
  en: {
    region: 'Profile',
    identidad: 'Your reading',
    cambiarNombre: 'Change name',
    nombre: 'Your name',
    cambiarFoto: 'Change profile photo',
    quitarFoto: 'Remove photo',
    descripcion: 'Your library and reading activity, only on this device.',
    actividad: 'Your activity',
    documentos: 'Books in your library',
    enCurso: 'Books in progress',
    hoy: 'Minutes read today',
    semana: 'Minutes in the last 7 days',
    actualizar: 'Refresh',
    biblioteca: 'Explore your library',
    sinActividad: 'Your activity will appear here when you start reading.',
    error: 'Your activity could not be loaded. You can keep using the library and reader.'
  },
  pt: {
    region: 'Perfil',
    identidad: 'Sua leitura',
    cambiarNombre: 'Alterar nome',
    nombre: 'Seu nome',
    cambiarFoto: 'Alterar foto do perfil',
    quitarFoto: 'Remover foto',
    descripcion: 'Sua biblioteca e atividade de leitura, apenas neste dispositivo.',
    actividad: 'Sua atividade',
    documentos: 'Livros na sua biblioteca',
    enCurso: 'Leituras em curso',
    hoy: 'Minutos lidos hoje',
    semana: 'Minutos nos últimos 7 dias',
    actualizar: 'Atualizar',
    biblioteca: 'Explorar sua biblioteca',
    sinActividad: 'Sua atividade aparecerá aqui quando você começar a ler.',
    error:
      'Não foi possível carregar sua atividade. Você pode continuar usando a biblioteca e o leitor.'
  }
};
