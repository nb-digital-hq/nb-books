<!--
  @component
  Sección de Accesibilidad de Ajustes.
-->
<script lang="ts">
  import type { SettingValue } from '$lib/bindings';

  import Switch from '../Switch.svelte';
  import Seccion from '../vistas/Seccion.svelte';

  interface Props {
    valores: ReadonlyMap<string, SettingValue>;
    texto: (clave: string) => string;
    alCambiar: (clave: string, valor: SettingValue) => void;
  }

  let { valores, texto, alCambiar }: Props = $props();

  const bandera = (clave: string) => valores.get(clave) === true;
</script>

<Seccion titulo={texto('accesibilidad')}>
  <div class="nb-fila">
    <span class="nb-fila-texto">
      {texto('altoContraste')}
      <span class="nb-ayuda">{texto('altoContrasteAyuda')}</span>
    </span>
    <Switch
      etiqueta={texto('altoContraste')}
      activo={bandera('high_contrast')}
      alCambiar={(v) => alCambiar('high_contrast', v)}
    />
  </div>
  <div class="nb-fila">
    <span class="nb-fila-texto">
      {texto('movimientoReducido')}
      <span class="nb-ayuda">{texto('movimientoAyuda')}</span>
    </span>
    <Switch
      etiqueta={texto('movimientoReducido')}
      activo={bandera('reduced_motion')}
      alCambiar={(v) => alCambiar('reduced_motion', v)}
    />
  </div>
</Seccion>
