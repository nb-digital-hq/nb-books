# ADR-017: reducción de subsistemas del escritorio

> **Estado:** Aceptado e implementado.

## Contexto

El escritorio reduce su superficie de mantenimiento y distribución. La decisión de producto retira el sistema
de complementos y los catálogos remotos y exige fuentes de diccionarios descargables con procedencia y licencia
permisiva verificadas. Esta decisión sustituye las partes de ADR-012 y ADR-013 que describían complementos,
Descubrir y diccionarios instalables; sus restantes decisiones siguen vigentes.

## Decisión

Se eliminan el motor WebAssembly, manifiestos, permisos, registro, herramientas y contribuciones de extensiones,
así como OPDS y el destino Descubrir. Se retira la instalación local StarDict por el resultado de la
[revisión de fuentes](../architecture/lookup.md). Se mantienen los temas y modos nativos, la consulta en línea
existente y los datos de estudio y lectura. No se añaden proveedores de consulta nuevos. Se retiran los cinco errores exclusivos de complementos y sus
traducciones; los catorce códigos activos conservan nombre, serialización y significado. Los códigos retirados no
se reutilizan. El Protocolo 1 móvil no producía esos errores y conserva sus respuestas.

Las migraciones V1–V46 se conservan literalmente, junto con su registro en `db/migrations.rs`. Las tablas
históricas de los subsistemas retirados permanecen inertes para abrir bases existentes sin alterar su historial.
No se añade una migración destructiva. El contrato móvil Protocolo 1 y su almacenamiento permanecen vigentes.
`ring` se conserva por TLS y firmas de publicaciones; la generación de claves pasa a `artefactos.rs`.

## Alternativas descartadas

* Ocultar las vistas conservando motores y comandos: mantiene dependencias y superficie de ataque sin uso.
* Borrar o renumerar migraciones: rompe el historial persistido de bases existentes.
* Ofrecer un catálogo completo sin verificar la licencia de cada paquete: confunde la licencia del lector con
  la de las obras descargadas.
* Añadir un nuevo motor o convertir WordNet durante esta retirada: amplía el alcance y no entrega por sí solo
  un catálogo revisado listo para descargar.

## Consecuencias

Desaparecen los formatos, citas bibliográficas, temas, modos, vistas, órdenes y ambientes aportados por paquetes.
Las anotaciones y sus exportaciones nativas siguen disponibles. Los prototipos HTML sin consumidor de runtime
se retiran; las pruebas activas de lectura, estudio, seguridad y móvil siguen formando parte de la verificación.
