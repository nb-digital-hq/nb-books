<!--
  @component
  Sección única de Apariencia en Ajustes (patrón visual compartido con NB Sound):
  idioma, lenguaje de diseño (Tonal / Suave / Nítido), selector completo de temas,
  tipografía de interfaz y tamaño. Sin selector de acento individual: cada tema
  conserva su propia paleta armónica.
-->
<script lang="ts">
  import type { SettingValue } from '$lib/bindings';
  import { IDIOMAS, NOMBRE_DEL_IDIOMA, idioma } from '$lib/i18n';
  import { TEXTOS_DE_PANELES } from '$lib/i18n/locales/paneles';

  import { NOMBRES_DE_TEMAS } from '$lib/i18n/locales/temas';

  import { DESIGN_STYLE_CATALOG, parseDesignStyle } from '../lenguajes/base/contrato';
  import { GRUPOS_TEMAS, TEMAS_SUITE } from '../temas';
  import { interpretarTipografiaUi, TIPOGRAFIAS_UI } from '../tipografias';
  import Seccion from '../vistas/Seccion.svelte';

  interface Props {
    valores: ReadonlyMap<string, SettingValue>;
    texto: (clave: string) => string;
    alCambiar: (clave: string, valor: SettingValue) => void;
  }

  let { valores, texto, alCambiar }: Props = $props();

  const tBarra = $derived(TEXTOS_DE_PANELES[idioma()].barraLectura);
  const lang = $derived(idioma());
  const nombresDeTemas = $derived(NOMBRES_DE_TEMAS[lang]);
  const cadena = (clave: string, defecto: string) => {
    const v = valores.get(clave);
    return typeof v === 'string' ? v : defecto;
  };
  const escala = () =>
    typeof valores.get('font_scale') === 'number' ? Number(valores.get('font_scale')) : 1;

  let grupoEscala = $state<HTMLElement>();

  /**
   * Cambiar el tamaño recoloca toda la página: sin esto, el selector que se
   * acababa de pulsar se iba fuera de la vista y había que buscarlo otra vez.
   */
  function elegirEscala(valor: number) {
    alCambiar('font_scale', valor / 100);
    requestAnimationFrame(() => grupoEscala?.scrollIntoView({ block: 'center' }));
  }

  const idiomaSeleccionado = $derived(cadena('language', lang));
  const temaElegido = $derived(cadena('theme', 'system'));
  const lenguajeElegido = $derived(parseDesignStyle(valores.get('design_style')));
  const tipografiaElegida = $derived(interpretarTipografiaUi(valores.get('ui_font_family')));
  const gruposCatalogo = $derived(
    GRUPOS_TEMAS.map((grupo) => ({
      nombre:
        grupo === 'personal'
          ? tBarra.grupoPersonal
          : grupo
              .replace('nb_', 'NB ')
              .replace(/\b\w/g, (c) => c.toUpperCase())
              .replace('Nb ', 'NB ')
              .replace('Selfcare', 'SelfCare'),
      temas: TEMAS_SUITE.filter((tema) => tema.grupo === grupo)
    }))
  );
</script>

<Seccion titulo={texto('apariencia')}>
  <div class="nb-fila">
    <span class="nb-fila-texto">
      {texto('idioma')}
      <span class="nb-ayuda">{texto('idiomaTexto')}</span>
    </span>
    <div class="nb-escalas" role="radiogroup" aria-label={texto('idioma')}>
      {#each IDIOMAS as codigo (codigo)}
        <button
          type="button"
          role="radio"
          lang={codigo}
          aria-checked={idiomaSeleccionado === codigo}
          class:activa={idiomaSeleccionado === codigo}
          onclick={() => alCambiar('language', codigo)}
        >
          {NOMBRE_DEL_IDIOMA[codigo]}
        </button>
      {/each}
    </div>
  </div>

  <h3 class="nb-apariencia-h3">{tBarra.lenguajeVisual}</h3>
  <div class="nb-lenguajes" role="radiogroup" aria-label={tBarra.lenguajeVisual}>
    {#each DESIGN_STYLE_CATALOG as estilo (estilo.id)}
      <button
        type="button"
        role="radio"
        class="nb-lenguaje-opcion"
        class:elegido={lenguajeElegido === estilo.id}
        aria-checked={lenguajeElegido === estilo.id}
        onclick={() => alCambiar('design_style', estilo.id)}
      >
        <span class="nb-muestra-lenguaje" data-estilo={estilo.id} aria-hidden="true">
          <i></i><span><i></i><i></i></span>
        </span>
        <strong>{estilo.labels[lang]}</strong>
        <small class="nb-lenguaje-descripcion">{estilo.descriptions[lang]}</small>
      </button>
    {/each}
  </div>

  {#each gruposCatalogo as grupo (grupo.nombre)}
    {#if grupo.temas.length > 0}
      <h3 class="nb-apariencia-h3">{grupo.nombre}</h3>
      <div class="nb-maquetas-rejilla" role="radiogroup" aria-label={grupo.nombre}>
        {#each grupo.temas as item (item.id)}
          {@const elegido = temaElegido === item.id}
          <button
            type="button"
            role="radio"
            class="nb-maqueta-tarjeta"
            data-tema={item.id}
            class:elegido
            aria-checked={elegido}
            onclick={() => alCambiar('theme', item.id)}
          >
            <span
              class="nb-maqueta-tema"
              style:--fondo={item.colores.fondo}
              style:--superficie={item.colores.superficie}
              style:--elevado={item.colores.fondoElevado}
              style:--acento={item.colores.acento}
              aria-hidden="true"
            >
              <span class="nb-maqueta-lateral"></span>
              <span class="nb-maqueta-principal">
                <span class="nb-maqueta-cabecera"></span>
                <span class="nb-maqueta-cuerpo">
                  <span class="nb-maqueta-caja"></span>
                  <span class="nb-maqueta-boton"></span>
                </span>
              </span>
            </span>
            <span class="nb-nombre-tema">{nombresDeTemas[item.id] ?? item.nombre}</span>
          </button>
        {/each}
      </div>
    {/if}
  {/each}

  <h3 class="nb-apariencia-h3">{tBarra.tipografiaInterfaz}</h3>
  <div class="nb-tipografias" role="radiogroup" aria-label={tBarra.tipografiaInterfaz}>
    {#each TIPOGRAFIAS_UI as familia (familia.id)}
      {@const elegida = tipografiaElegida === familia.id}
      <button
        type="button"
        role="radio"
        class="nb-tipografia-opcion"
        class:elegido={elegida}
        aria-checked={elegida}
        style:font-family={familia.pila}
        onclick={() => alCambiar('ui_font_family', familia.id)}
      >
        <strong>{familia.nombre}</strong>
        <!-- Muestra visual tipográfica. check-i18n: no es texto de negocio -->
        <span>{texto('muestraTipografia')}</span>
      </button>
    {/each}
  </div>

  <div class="nb-fila">
    <span class="nb-fila-texto">{texto('escala')}</span>
    <div class="nb-escalas" role="radiogroup" aria-label={texto('escala')} bind:this={grupoEscala}>
      {#each [75, 90, 100, 110, 125, 150] as valor (valor)}
        <button
          type="button"
          role="radio"
          aria-checked={Math.round(escala() * 100) === valor}
          class:activa={Math.round(escala() * 100) === valor}
          onclick={() => elegirEscala(valor)}>{valor} %</button
        >
      {/each}
    </div>
  </div>
</Seccion>

<style>
  .nb-apariencia-h3 {
    margin: var(--nb-space-3) 0 0;
    color: var(--m3c-on-surface);
    font-family: var(--nb-font-ui);
    font-size: var(--nb-text-md);
    line-height: 1.2;
    font-weight: 600;
  }

  .nb-escalas {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-1);
    padding: var(--nb-space-1);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-segmentado);
  }

  .nb-escalas button {
    min-width: 3.5rem;
    height: 2.25rem;
    padding: 0 var(--nb-space-3);
    border: 0;
    border-radius: var(--nb-radio-segmento);
    background: none;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition:
      background var(--nb-motion-fast) var(--nb-easing),
      color var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-escalas button:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .nb-escalas button.activa {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .nb-lenguajes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--nb-space-3);
  }

  .nb-lenguaje-opcion {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    padding: var(--nb-space-3);
    border: 2px solid transparent;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      border-color var(--nb-motion-fast) var(--nb-easing),
      background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-lenguaje-opcion:hover {
    background: var(--m3c-surface-container);
  }

  .nb-lenguaje-opcion strong {
    font-size: var(--nb-text-md);
    font-weight: 700;
  }

  .nb-lenguaje-descripcion {
    color: var(--m3c-on-surface-variant);
    font-size: 83.333333%;
    line-height: 1.45;
  }

  .nb-muestra-lenguaje {
    display: flex;
    width: 100%;
    height: 4rem;
    gap: var(--nb-space-2);
    padding: var(--nb-space-2);
    border-radius: var(--nb-radius-sm);
    background: var(--m3c-surface);
    box-sizing: border-box;
  }

  .nb-muestra-lenguaje i {
    display: block;
    width: 1rem;
    height: 100%;
    border-radius: var(--nb-radius-sm);
    background: var(--m3c-primary-container);
  }

  .nb-muestra-lenguaje span {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--nb-space-1);
  }

  .nb-muestra-lenguaje span i {
    width: 100%;
  }

  .nb-muestra-lenguaje[data-estilo='material'] {
    border-radius: var(--nb-radius-lg);
  }

  .nb-muestra-lenguaje[data-estilo='cupertino'] > i {
    border-radius: var(--nb-radius-full);
    background: var(--m3c-primary);
  }

  .nb-muestra-lenguaje[data-estilo='fluent'] i {
    border-radius: 0;
    border-left: 3px solid var(--m3c-primary);
  }

  .nb-maquetas-rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr));
    gap: var(--nb-space-2);
  }

  .nb-maqueta-tarjeta,
  .nb-tipografia-opcion {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    padding: var(--nb-space-2);
    border: 2px solid transparent;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      border-color var(--nb-motion-fast) var(--nb-easing),
      background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-maqueta-tarjeta:hover,
  .nb-tipografia-opcion:hover {
    background: var(--m3c-surface-container);
  }

  .elegido {
    border-color: var(--m3c-primary);
  }

  .nb-maqueta-tema {
    position: relative;
    display: flex;
    width: 100%;
    height: 3.5rem;
    overflow: hidden;
    border-radius: var(--nb-radius-sm);
    background: var(--fondo);
  }

  .nb-maqueta-lateral {
    width: 24%;
    height: 100%;
    background: var(--superficie);
  }

  .nb-maqueta-principal {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }

  .nb-maqueta-cabecera {
    width: 100%;
    height: 30%;
    background: var(--elevado);
  }

  .nb-maqueta-cuerpo {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-1);
    padding: var(--nb-space-1);
  }

  .nb-maqueta-caja {
    flex: 1 1 auto;
    height: 80%;
    border-radius: var(--nb-radius-sm);
    background: var(--superficie);
  }

  .nb-maqueta-boton {
    flex-shrink: 0;
    width: 1rem;
    height: 80%;
    border-radius: var(--nb-radius-sm);
    background: var(--acento);
  }

  /* Entero, aunque ocupe dos renglones: dos temas solo se distinguen por la última palabra. */
  .nb-nombre-tema {
    font-size: var(--nb-text-xs);
    font-weight: 500;
    line-height: 1.25;
  }

  .nb-tipografias {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--nb-space-2);
  }

  .nb-tipografia-opcion strong {
    font-size: var(--nb-text-md);
  }

  .nb-tipografia-opcion span {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-sm);
  }
</style>
