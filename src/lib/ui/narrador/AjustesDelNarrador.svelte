<!--
  @component
  El narrador en pantalla, desde el panel de voz: si sale, dónde, quién es, en qué
  sala lee y dónde se sienta, con una muestra de cómo queda.

  Contrato: docs/architecture/voice-services.md.
-->
<script lang="ts">
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DEL_NARRADOR } from '$lib/i18n/locales/narrador';

  import Select from '../Select.svelte';
  import Switch from '../Switch.svelte';
  import {
    CUANTAS_PRENDAS,
    CUANTOS_PEINADOS,
    type Escenario,
    leerEscenario,
    lookDe,
    type Retoque
  } from './aspecto';
  import { PELOS, PIELES, ROPAS } from './colores';
  import {
    ASIENTOS,
    COLOCACIONES,
    ESQUINAS,
    NOMBRES,
    type NombreDelElenco,
    SALAS,
    TAMANOS
  } from './elenco';
  import Narrador from './Narrador.svelte';

  interface Props {
    /** Tal como está en las preferencias. */
    guardado: string;
    /** Donde ya se le ve y solo tiene un sitio: ni muestra ni «dónde». */
    sinSitio?: boolean;
    /** Lo abierto son páginas fijas: su texto no puede rodear a nadie. */
    paginasFijas?: boolean;
    alCambiar: (nuevo: string) => void;
  }

  let { guardado, sinSitio = false, paginasFijas = false, alCambiar }: Props = $props();

  const escenario = $derived(leerEscenario(guardado));

  const t = $derived(TEXTOS_DEL_NARRADOR[idioma()]);
  const cambiar = (parte: Partial<Escenario>) =>
    alCambiar(JSON.stringify({ ...escenario, ...parte }));
  const retocar = (parte: Retoque) => cambiar({ retoque: { ...escenario.retoque, ...parte } });
  const look = $derived(lookDe(escenario));

  const COLORES = [
    ['piel', PIELES],
    ['pelo', PELOS],
    ['arriba', ROPAS]
  ] as const;

  /** Lo que se elige por número, con las opciones que hay. */
  const NUMEROS = [
    ['peinado', CUANTOS_PEINADOS],
    ['prenda', CUANTAS_PRENDAS],
    ['gafas', 3]
  ] as const;
</script>

<section class="nb-ajustes-narrador" aria-label={t.titulo}>
  <div class="nb-fila">
    <h3>{t.titulo}</h3>
    <Switch
      etiqueta={t.titulo}
      activo={escenario.visible}
      alCambiar={(visible) => cambiar({ visible })}
    />
  </div>
  <p class="nb-ayuda">{t.ayuda}</p>

  {#if escenario.visible}
    {#if !sinSitio}
      <div class="nb-muestra">
        <Narrador escenario={{ ...escenario, globo: false }} sonando={false} />
      </div>
    {/if}

    <div class="nb-elenco" role="radiogroup" aria-label={t.quien}>
      {#each NOMBRES as nombre (nombre)}
        <button
          type="button"
          role="radio"
          class="nb-quien"
          aria-checked={escenario.quien === nombre}
          onclick={() => cambiar({ quien: nombre as NombreDelElenco, retoque: {} })}
        >
          {t.nombres[nombre]}
        </button>
      {/each}
    </div>

    {#if !sinSitio}
      <div class="nb-fila">
        <span>{t.donde}</span>
        <Select
          etiqueta={t.donde}
          alineacion="derecha"
          valor={escenario.colocacion}
          opciones={COLOCACIONES.map((c) => [c, t.colocaciones[c]] as const)}
          alCambiar={(v) => cambiar({ colocacion: v as Escenario['colocacion'] })}
        />
      </div>
      {#if escenario.colocacion === 'cuadro'}
        <div class="nb-cuadro">
          <div class="nb-hoja" role="radiogroup" aria-label={t.esquina}>
            {#each ESQUINAS as esquina (esquina)}
              <button
                type="button"
                role="radio"
                class="nb-esquina"
                data-esquina={esquina}
                aria-checked={escenario.esquina === esquina}
                aria-label={t.esquinas[esquina]}
                title={t.esquinas[esquina]}
                onclick={() => cambiar({ esquina })}
              ></button>
            {/each}
          </div>
          <div class="nb-cuadro-lado">
            <div class="nb-tamanos" role="radiogroup" aria-label={t.tamano}>
              {#each TAMANOS as tamano (tamano)}
                <button
                  type="button"
                  role="radio"
                  class="nb-quien"
                  aria-checked={escenario.tamano === tamano}
                  onclick={() => cambiar({ tamano })}
                >
                  {t.tamanos[tamano]}
                </button>
              {/each}
            </div>
            <p class="nb-ayuda">{paginasFijas ? t.enPdf : t.arrastra}</p>
          </div>
        </div>
      {/if}
    {/if}
    <div class="nb-fila">
      <span>{t.sala}</span>
      <Select
        etiqueta={t.sala}
        alineacion="derecha"
        valor={escenario.sala}
        opciones={SALAS.map((s) => [s, t.salas[s]] as const)}
        alCambiar={(v) => cambiar({ sala: v as Escenario['sala'] })}
      />
    </div>
    <div class="nb-fila">
      <span>{t.asiento}</span>
      <Select
        etiqueta={t.asiento}
        alineacion="derecha"
        valor={escenario.asiento}
        opciones={ASIENTOS.map((s) => [s, t.asientos[s]] as const)}
        alCambiar={(v) => cambiar({ asiento: v as Escenario['asiento'] })}
      />
    </div>
    <div class="nb-fila">
      <span>{t.globo}</span>
      <Switch
        etiqueta={t.globo}
        activo={escenario.globo}
        alCambiar={(globo) => cambiar({ globo })}
      />
    </div>

    <details class="nb-retoque">
      <summary>{t.retocar}</summary>
      {#each COLORES as [clave, colores] (clave)}
        <div class="nb-tira" role="radiogroup" aria-label={t[clave]}>
          <span class="nb-tira-nombre">{t[clave]}</span>
          {#each colores as color, i (color)}
            <button
              type="button"
              role="radio"
              class="nb-color"
              style:--color={color}
              aria-checked={look[clave] === color}
              aria-label={`${t[clave]} ${i + 1}`}
              onclick={() => retocar({ [clave]: color })}
            ></button>
          {/each}
        </div>
      {/each}
      {#each NUMEROS as [clave, cuantos] (clave)}
        <label class="nb-tira">
          <span class="nb-tira-nombre">{t[clave]}</span>
          <input
            type="range"
            min="0"
            max={cuantos - 1}
            value={look[clave]}
            oninput={(e) => retocar({ [clave]: Number(e.currentTarget.value) })}
          />
        </label>
      {/each}
    </details>
  {/if}
</section>

<style>
  .nb-ajustes-narrador {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
    padding-block-start: var(--nb-space-3);
    border-block-start: 1px solid var(--nb-border);
  }

  /* Si la opción elegida no cabe al lado de su nombre, baja al renglón siguiente. */
  .nb-fila {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-1) var(--nb-space-3);
    min-height: 32px;
    font-size: var(--nb-text-sm);
  }

  h3 {
    margin: 0;
    font-size: var(--nb-text-md);
    font-weight: 600;
  }

  .nb-ayuda {
    margin: 0;
    color: var(--nb-text-muted);
    font-size: var(--nb-text-sm);
  }

  .nb-muestra {
    height: 11rem;
    overflow: hidden;
    border-radius: var(--nb-radius-md);
  }

  .nb-elenco {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--nb-space-1);
  }

  .nb-quien {
    min-height: 2.25rem;
    padding: 0 var(--nb-space-1);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-full);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    cursor: pointer;
  }

  .nb-quien[aria-checked='true'] {
    border-color: transparent;
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }

  .nb-cuadro {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
  }

  .nb-cuadro-lado {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    gap: var(--nb-space-2);
    min-width: 0;
  }

  .nb-tamanos {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-1);
  }

  .nb-tamanos .nb-quien {
    flex: 1 1 auto;
    padding-inline: var(--nb-space-2);
  }

  /* Una hoja en pequeño, con sus renglones y las cuatro esquinas. */
  .nb-hoja {
    display: grid;
    grid-template: repeat(2, minmax(0, 1fr)) / repeat(2, minmax(0, 1fr));
    flex: 0 0 auto;
    gap: var(--nb-space-2);
    width: 6.5rem;
    height: 8rem;
    padding: var(--nb-space-2);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-sm);
    background: repeating-linear-gradient(
      var(--m3c-surface-container-lowest) 0 6px,
      var(--m3c-outline-variant) 6px 8px
    );
  }

  .nb-esquina {
    min-width: 0;
    padding: 0;
    border: 2px solid var(--m3c-outline);
    border-radius: var(--nb-radius-xs);
    background: var(--m3c-surface-container-lowest);
    cursor: pointer;
  }

  .nb-esquina:hover {
    border-color: var(--m3c-primary);
  }

  .nb-esquina[aria-checked='true'] {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary);
  }

  .nb-retoque summary {
    padding-block: var(--nb-space-2);
    font-size: var(--nb-text-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .nb-tira {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-1);
    padding-block: var(--nb-space-1);
  }

  .nb-tira-nombre {
    flex: 0 0 5rem;
    color: var(--nb-text-muted);
    font-size: var(--nb-text-sm);
  }

  .nb-tira input {
    flex: 1 1 8rem;
    accent-color: var(--m3c-primary);
  }

  .nb-color {
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: 2px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-full);
    background: var(--color);
    cursor: pointer;
  }

  .nb-color[aria-checked='true'] {
    border-color: var(--m3c-surface);
    box-shadow: 0 0 0 2px var(--m3c-primary);
  }
</style>
