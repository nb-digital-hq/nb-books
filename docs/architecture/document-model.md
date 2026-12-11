# Modelo de documentos

> **Estado:** Implementado en `src-tauri/src/library.rs`.

NB Books se centra en el documento y en lo que la persona hace con él, no en la extensión del archivo. A nivel
de dominio y de interfaz se trabaja con **documentos**; el formato decide qué lector los abre, y la búsqueda, las
anotaciones y la gestión son las mismas para todos.

## Formatos

| Formato | Tipo de medio | Lector |
|---|---|---|
| EPUB | `application/epub+zip` | Paginado o continuo, con tipografía por libro |
| PDF | `application/pdf` | Páginas renderizadas con PDFium |
| Cómic CBZ | `application/vnd.comicbook+zip` | Páginas de imagen, con `ComicInfo.xml` como metadatos |

El formato se reconoce **por contenido**, leyendo el principio y el final del archivo. La extensión es solo una
pista: un PDF llamado `.epub` se trata como PDF, porque fiarse del nombre sería creer a quien lo puso.

## Biblioteca referenciada

Los archivos permanecen donde están. NB Books extrae metadatos, crea índices y guarda referencias; nunca copia,
renombra ni mueve un archivo, y dar de baja un documento no lo borra del disco. Así funciona igual con bibliotecas
en un disco externo, un NAS o una carpeta sincronizada, sin duplicar gigabytes. La identidad de cada obra sale de
su contenido, de modo que un archivo movido o renombrado sigue siendo la misma obra
([almacenamiento](storage.md)).
