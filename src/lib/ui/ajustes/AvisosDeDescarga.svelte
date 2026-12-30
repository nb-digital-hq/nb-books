<!--
  @component
  Lo que una descarga de modelo tiene que decir cuando se para: que sigue desde otro
  sitio y hay que autorizarlo, o por qué falló. Es igual para la IA y para las voces.
-->
<script lang="ts">
  import { traducirError } from '$lib/i18n/errores';

  import Button from '../Button.svelte';

  interface Props {
    /** El anfitrión que falta por autorizar. */
    pide: string | null;
    fallo: string | null;
    /** Qué se envía al descargar, dicho por el runtime. */
    queSale: string;
    texto: (clave: string) => string;
    alAutorizar?: (host: string) => void;
  }

  let { pide, fallo, queSale, texto, alAutorizar }: Props = $props();
</script>

{#if pide}
  <div class="nb-modelo-confirmar" role="status">
    <p class="nb-ayuda">
      {texto('modeloSigueDesde')} <strong>{pide}</strong>{texto('modeloRedDeDistribucion')}
      {texto('modeloQueSale')}
      {queSale}.
    </p>
    <div class="nb-acciones-diagnostico">
      <Button onclick={() => alAutorizar?.(pide)}>{texto('modeloAutorizarYSeguir')}</Button>
    </div>
  </div>
{/if}

{#if fallo}
  <p class="nb-fallo" role="alert">
    {fallo === 'DOCUMENT_CORRUPTED' ? texto('modeloNoCoincide') : traducirError(fallo)}
  </p>
{/if}
