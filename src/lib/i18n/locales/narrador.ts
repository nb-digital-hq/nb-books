/**
 * Los textos del narrador en pantalla, en los tres idiomas. Aparte del diccionario
 * por el presupuesto de arranque, como los de `audio.ts`.
 */
import type { Idioma } from '../diccionario';

const nombres = {
  ines: 'Inés',
  bruno: 'Bruno',
  amara: 'Amara',
  teo: 'Teo',
  yuki: 'Yuki',
  dario: 'Darío',
  vera: 'Vera',
  otto: 'Otto'
};

const es = {
  titulo: 'Narrador en pantalla',
  ayuda: 'Un personaje te lee el libro mientras suena la voz.',
  quien: 'Quién lee',
  donde: 'Dónde',
  sala: 'Sala',
  asiento: 'Asiento',
  globo: 'Globo con lo que lee',
  retocar: 'Cambiar su aspecto',
  piel: 'Piel',
  pelo: 'Pelo',
  arriba: 'Ropa',
  peinado: 'Peinado',
  prenda: 'Prenda',
  gafas: 'Gafas',
  nombres,
  colocaciones: {
    derecha: 'A la derecha del libro',
    izquierda: 'A la izquierda del libro',
    completa: 'Pantalla completa',
    cuadro: 'En una esquina'
  },
  esquina: 'Esquina',
  esquinas: {
    'arriba-izquierda': 'Arriba a la izquierda',
    'arriba-derecha': 'Arriba a la derecha',
    'abajo-izquierda': 'Abajo a la izquierda',
    'abajo-derecha': 'Abajo a la derecha'
  },
  tamano: 'Tamaño',
  tamanos: { pequeno: 'Pequeño', mediano: 'Mediano', grande: 'Grande' },
  arrastra: 'El texto lo rodea. También puedes arrastrarlo a otra esquina.',
  enPdf: 'Las páginas de un PDF no se pueden recolocar: aquí se queda en el margen, sin taparlas.',
  mover: 'Arrástralo a otra esquina',
  salas: {
    biblioteca: 'Biblioteca',
    estudio: 'Estudio de pódcast',
    cabana: 'Cabaña con lluvia',
    jardin: 'Jardín',
    azotea: 'Azotea de noche',
    cafe: 'Café'
  },
  asientos: {
    sillon: 'Sillón',
    sofa: 'Sofá',
    mecedora: 'Mecedora',
    estudio: 'Silla de estudio',
    puf: 'Puf'
  }
};

export const TEXTOS_DEL_NARRADOR: Record<Idioma, typeof es> = {
  es,
  en: {
    titulo: 'On-Screen Narrator',
    ayuda: 'A character reads the book to you while the voice plays.',
    quien: 'Who reads',
    donde: 'Where',
    sala: 'Room',
    asiento: 'Seat',
    globo: 'Speech bubble',
    retocar: 'Change their look',
    piel: 'Skin',
    pelo: 'Hair',
    arriba: 'Clothes',
    peinado: 'Hairstyle',
    prenda: 'Garment',
    gafas: 'Glasses',
    nombres,
    colocaciones: {
      derecha: 'To the right of the book',
      izquierda: 'To the left of the book',
      completa: 'Full screen',
      cuadro: 'In a corner'
    },
    esquina: 'Corner',
    esquinas: {
      'arriba-izquierda': 'Top left',
      'arriba-derecha': 'Top right',
      'abajo-izquierda': 'Bottom left',
      'abajo-derecha': 'Bottom right'
    },
    tamano: 'Size',
    tamanos: { pequeno: 'Small', mediano: 'Medium', grande: 'Large' },
    arrastra: 'The text flows around it. You can also drag it to another corner.',
    enPdf: 'PDF pages cannot be rearranged: here it stays in the margin, without covering them.',
    mover: 'Drag it to another corner',
    salas: {
      biblioteca: 'Library',
      estudio: 'Podcast studio',
      cabana: 'Rainy cabin',
      jardin: 'Garden',
      azotea: 'Rooftop at night',
      cafe: 'Café'
    },
    asientos: {
      sillon: 'Armchair',
      sofa: 'Sofa',
      mecedora: 'Rocking chair',
      estudio: 'Studio chair',
      puf: 'Beanbag'
    }
  },
  pt: {
    titulo: 'Narrador na tela',
    ayuda: 'Um personagem lê o livro para você enquanto a voz toca.',
    quien: 'Quem lê',
    donde: 'Onde',
    sala: 'Sala',
    asiento: 'Assento',
    globo: 'Balão com o que lê',
    retocar: 'Mudar a aparência',
    piel: 'Pele',
    pelo: 'Cabelo',
    arriba: 'Roupa',
    peinado: 'Penteado',
    prenda: 'Peça',
    gafas: 'Óculos',
    nombres,
    colocaciones: {
      derecha: 'À direita do livro',
      izquierda: 'À esquerda do livro',
      completa: 'Tela cheia',
      cuadro: 'Em um canto'
    },
    esquina: 'Canto',
    esquinas: {
      'arriba-izquierda': 'Em cima à esquerda',
      'arriba-derecha': 'Em cima à direita',
      'abajo-izquierda': 'Embaixo à esquerda',
      'abajo-derecha': 'Embaixo à direita'
    },
    tamano: 'Tamanho',
    tamanos: { pequeno: 'Pequeno', mediano: 'Médio', grande: 'Grande' },
    arrastra: 'O texto o contorna. Você também pode arrastá-lo para outro canto.',
    enPdf:
      'As páginas de um PDF não podem ser reorganizadas: aqui ele fica na margem, sem cobri-las.',
    mover: 'Arraste-o para outro canto',
    salas: {
      biblioteca: 'Biblioteca',
      estudio: 'Estúdio de podcast',
      cabana: 'Cabana com chuva',
      jardin: 'Jardim',
      azotea: 'Terraço à noite',
      cafe: 'Café'
    },
    asientos: {
      sillon: 'Poltrona',
      sofa: 'Sofá',
      mecedora: 'Cadeira de balanço',
      estudio: 'Cadeira de estúdio',
      puf: 'Pufe'
    }
  }
};
