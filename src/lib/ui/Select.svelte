<!--
  @component
  Adaptador estable de selección sobre `MenuSelector` para garantizar un único
  control desplegable uniforme y accesible en toda la suite NB Digital.
-->
<script lang="ts">
  import MenuSelector from './MenuSelector.svelte';

  interface Props {
    etiqueta: string;
    valor: string;
    opciones: ReadonlyArray<readonly [string, string]>;
    alCambiar: (valor: string) => void;
    prefijo?: string;
    id?: string;
    alineacion?: 'izquierda' | 'derecha';
  }

  let {
    etiqueta,
    valor,
    opciones,
    alCambiar,
    prefijo,
    id,
    alineacion = 'izquierda'
  }: Props = $props();
</script>

<MenuSelector
  {id}
  ariaLabel={etiqueta}
  {prefijo}
  {alineacion}
  {valor}
  opciones={opciones.map(([val, label]) => ({ valor: val, etiqueta: label }))}
  onchange={(nuevoValor) => alCambiar(String(nuevoValor))}
/>
