# NB Books Mobile

NB Books Mobile es el lector de NB Books para el teléfono. Recibe los libros que elijas de tu biblioteca y te
devuelve lo que anotes, leas y estudies en él. Los dos se hablan **solo dentro de tu red local**: no hay cuenta, ni
nube, ni nada que pase por internet.

## Emparejar un teléfono

1. En NB Books, abre **Ajustes, Teléfonos** y pulsa **Emparejar un Teléfono**.
2. En el teléfono, abre NB Books Mobile y escanea el código QR. Si la cámara no puede, escribe el código de ocho
   letras que aparece debajo.
3. Listo. El código vale una sola vez y caduca en cinco minutos.

Mientras haya un teléfono que lo necesite, deja encendido **Permitir Teléfonos en la Red Local**. Apagado, NB Books
no escucha en ningún puerto y el teléfono sigue leyendo lo que ya descargó.

Si el cortafuegos del sistema (el de Windows, `ufw` o firewalld en Linux, o el de aplicaciones de macOS) bloquea a
NB Books, **Dispositivos** lo avisa al encender el servidor y ofrece **Permitir en el cortafuegos**, que abre la
ventana de administrador del propio sistema para dejar pasar los puertos 8831 a 8899 y el anuncio en la red local
(mDNS). Si dices que no, el aviso se queda y puedes volver a pedirlo. En macOS, el sistema también pide permiso de
red local la primera vez.

En el teléfono, si la cámara no tiene permiso, el lector del QR lo explica y ofrece **Abrir ajustes** o escribir el
código.

## Qué viaja y en qué sentido

| Qué | Sentido |
|---|---|
| Los libros que eliges, con su ficha y su portada | Del PC al teléfono, solo cuando los descargas |
| Anotaciones, marcadores, trazos, vocabulario y repasos | De los dos lados, sumándose: nunca se pisan |
| Por dónde vas | Cada dispositivo guarda el suyo; al abrir un libro, si el otro va más adelante, se te ofrece saltar |
| Tarjetas que escribes tú y correcciones de «Quién es quién» | De los dos lados; en una tarjeta vale la última edición |
| Notas de Estudio | Si la editaste en los dos sitios a la vez, la del teléfono llega como nota nueva |
| Los libros que añades en el teléfono | Se quedan en el teléfono |

La búsqueda en toda la biblioteca y las funciones de estudio con IA usan el PC, así que solo funcionan con el
teléfono conectado a él.

## Leer en el PC

Desde el teléfono puedes manejar el lector del PC: abrir un libro, pasar página o capítulo, desplazarte con el
dedo y encender el avance automático. Mientras lo haces, el PC muestra **Controlado desde** con el nombre del
teléfono y un botón para cortarlo. Funciona en un solo sentido: el PC nunca maneja el teléfono.

## Dejar de usar un teléfono

En **Ajustes, Teléfonos**, pulsa **Revocar** junto a él. Pierde el acceso en ese momento; lo que ya descargó se
queda en el teléfono hasta que lo borres allí.
