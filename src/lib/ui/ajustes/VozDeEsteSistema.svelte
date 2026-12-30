<!--
  @component
  Las voces que ya trae el sistema, por la misma puerta por la que leen los libros: la del
  webview donde la hay y la del runtime donde no, que es lo que pasa en Linux.
-->
<script lang="ts">
  import { untrack } from 'svelte';

  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_PANELES } from '$lib/i18n/locales/paneles';
  import type { DeclaracionDeVoz, ProveedorDeVoz, VozDisponible } from '$lib/voz/contrato';
  import { catalogoLegible } from '$lib/voz/eleccion';
  import { fraseDeMuestra, type MuestraDeVoz } from '$lib/voz/muestra.svelte';
  import { VozDelRuntime } from '$lib/voz/runtime';
  import { VozDelSistema } from '$lib/voz/sistema';

  import Spinner from '../Spinner.svelte';
  import VocesParaElegir from './VocesParaElegir.svelte';

  interface Props {
    elegida: string;
    muestra: MuestraDeVoz;
    texto: (clave: string) => string;
    alElegir: (id: string) => void;
  }

  let { elegida, muestra, texto, alElegir }: Props = $props();

  const motivos = $derived(TEXTOS_DE_PANELES[idioma()].voz as Record<string, string>);

  let proveedor: ProveedorDeVoz | null = null;
  let declaracion = $state<DeclaracionDeVoz | null>(null);
  let voces = $state.raw<readonly VozDisponible[]>([]);

  $effect(() => {
    let vigente = true;
    const usar = (cual: ProveedorDeVoz) => {
      if (!vigente) return;
      proveedor = cual;
      declaracion = cual.declarar();
      voces = cual.voces();
      // Las de Linux no tienen nombre propio: se llaman como su idioma, y en inglés.
      if (!(cual instanceof VozDelRuntime)) return;
      const nombres = new Map(
        catalogoLegible(voces, untrack(idioma)).map((v) => [v.id, v.etiqueta])
      );
      voces = voces.map((v) => ({ ...v, nombre: nombres.get(v.id) ?? v.nombre }));
    };
    const buscar = async () => {
      const suya = new VozDelSistema();
      if (suya.declarar().disponible) return usar(suya);
      const delRuntime = new VozDelRuntime();
      await delRuntime.preparar();
      if (vigente) usar(delRuntime);
      else delRuntime.soltar();
    };
    void buscar();
    // Algunos sistemas entregan su catálogo un momento después de pedirlo.
    const sintesis = (globalThis as { speechSynthesis?: SpeechSynthesis }).speechSynthesis;
    const releer = () => void buscar();
    sintesis?.addEventListener?.('voiceschanged', releer);
    return () => {
      vigente = false;
      sintesis?.removeEventListener?.('voiceschanged', releer);
      if (proveedor instanceof VozDelRuntime) proveedor.soltar();
    };
  });

  const tocar = async (voz: VozDisponible) => {
    if (proveedor) await muestra.decir(voz.id, proveedor, fraseDeMuestra(voz.idioma));
  };
</script>

{#if !declaracion}
  <p class="nb-ayuda" role="status">
    <Spinner etiqueta={texto('vozCargando')} enLinea />
    {texto('vozCargando')}
  </p>
{:else if declaracion.disponible}
  <VocesParaElegir {voces} {elegida} {muestra} {tocar} {texto} {alElegir} />
{:else}
  <p class="nb-ayuda" role="status">
    {motivos[declaracion.motivo ?? 'sin-sintesis'] ?? motivos['sin-sintesis']}
  </p>
{/if}
