<!--
  @component
  Secciones de Red y Búsqueda / Índice de Ajustes.
-->
<script lang="ts">
  import type { IndexingReport, NetworkReport, SettingValue } from '$lib/bindings';
  import { idioma } from '$lib/i18n';

  import Button from '../Button.svelte';
  import Field from '../Field.svelte';
  import Icon from '../Icon.svelte';
  import Switch from '../Switch.svelte';
  import Seccion from '../vistas/Seccion.svelte';
  import { TOPES } from './tipos';

  interface Props {
    seccion: 'red' | 'permisos' | 'indice';
    valores: ReadonlyMap<string, SettingValue>;
    texto: (clave: string) => string;
    alCambiar: (clave: string, valor: SettingValue) => void;
    red?: NetworkReport | null;
    alRevocar?: (host: string, purpose: string) => void | Promise<void>;
    alAutorizarFuncion?: (funcion: 'metadata' | 'lookup' | 'ai') => void;
    /** Lleva a otra sección de Ajustes (p. ej. a configurar la IA externa). */
    alIrASeccion?: (seccion: 'modelos') => void;
    indice?: IndexingReport | null;
    indicePausado?: boolean;
    alPausarIndice?: (pausado: boolean) => void;
    alRehacerIndice?: () => void;
  }

  let {
    seccion,
    valores,
    texto,
    alCambiar,
    red = null,
    alRevocar,
    alAutorizarFuncion,
    alIrASeccion,
    indice = null,
    indicePausado = false,
    alPausarIndice,
    alRehacerIndice
  }: Props = $props();

  const cadena = (clave: string, defecto: string) => {
    const v = valores.get(clave);
    return typeof v === 'string' ? v : defecto;
  };
  const numero = (clave: string, defecto: number) => {
    const v = valores.get(clave);
    return typeof v === 'number' ? v : defecto;
  };
  const bandera = (clave: string) => valores.get(clave) === true;
  const iaExternaConfigurada = $derived(
    typeof valores.get('ai_host') === 'string' && String(valores.get('ai_host')).trim() !== ''
  );
  const fotosConcedidas = $derived(
    bandera('author_photos') && (red?.consents ?? []).some((c) => c.host === 'www.wikidata.org')
  );

  const ORDEN_PROPOSITOS: readonly string[] = [
    'metadata',
    'lookup',
    'update',
    'speech',
    'model',
    'ai'
  ];

  let revocando = $state<string | null>(null);
  async function revocarFuncion(proposito: string) {
    if (revocando) return;
    revocando = proposito;
    try {
      for (const permiso of red?.consents.filter((p) => p.purpose === proposito) ?? []) {
        await alRevocar?.(permiso.host, permiso.purpose);
      }
    } finally {
      revocando = null;
    }
  }

  const cifra = $derived(new Intl.NumberFormat(idioma()));
  const unDecimal = $derived(new Intl.NumberFormat(idioma(), { maximumFractionDigits: 1 }));
  const gigas = (bytes: number) => `${unDecimal.format(bytes / 1024 ** 3)} GB`;
</script>

{#if seccion === 'red' || seccion === 'permisos'}
  <Seccion titulo={texto(seccion === 'permisos' ? 'permisosSeccion' : 'red')}>
    {#if seccion === 'red'}
      <div class="nb-fila">
        <span class="nb-fila-texto">
          {texto('sinRed')}
          <span class="nb-ayuda">{texto('sinRedAyuda')}</span>
        </span>
        <Switch
          etiqueta={texto('sinRed')}
          activo={bandera('offline_mode')}
          alCambiar={(v) => alCambiar('offline_mode', v)}
        />
      </div>

      <div class="nb-fila">
        <span class="nb-fila-texto">
          {texto('fotosAutores')}
          <span class="nb-ayuda">{texto('fotosAutoresAyuda')}</span>
        </span>
        <Switch
          etiqueta={texto('fotosAutores')}
          activo={bandera('author_photos')}
          alCambiar={(v) => alCambiar('author_photos', v)}
        />
      </div>

      <Field etiqueta={texto('traductor')}>
        {#snippet children({ id })}
          <input
            {id}
            class="nb-entrada"
            type="text"
            inputmode="url"
            autocomplete="off"
            spellcheck="false"
            placeholder={texto('traductorEjemplo')}
            value={cadena('translation_host', '')}
            onchange={(evento) => alCambiar('translation_host', evento.currentTarget.value.trim())}
          />
        {/snippet}
      </Field>
      <p class="nb-ayuda">{texto('traductorAyuda')}</p>
    {/if}
    {#if seccion === 'permisos'}
      <h3 class="nb-subtitulo">{texto('permisosRapidos')}</h3>
      <p class="nb-ayuda">{texto('permisosRapidosAyuda')}</p>
      {#if alAutorizarFuncion}
        {@const tieneProp = (p: string) => (red?.consents ?? []).some((c) => c.purpose === p)}
        <ul class="nb-lista-ajustes">
          {#each [['metadata', 'permisoMetadatos'], ['lookup', 'permisoEnciclopedia'], ['ai', 'permisoIa']] as const as [fn, etiqueta] (fn)}
            <li class="nb-fila">
              <span class="nb-fila-texto">{texto(etiqueta)}</span>
              {#if tieneProp(fn)}
                <Button
                  variante="contorno"
                  deshabilitado={revocando !== null}
                  onclick={() => void revocarFuncion(fn)}>{texto('revocar')}</Button
                >
              {:else if fn === 'ai' && !iaExternaConfigurada}
                <!-- Sin proveedor escrito no hay nada que autorizar: se configura primero. -->
                <Button variante="contorno" onclick={() => alIrASeccion?.('modelos')}>
                  {texto('configurar')}
                </Button>
              {:else}
                <Button variante="contorno" onclick={() => alAutorizarFuncion(fn)}>
                  {texto('autorizar')}
                </Button>
              {/if}
            </li>
          {/each}
          <!-- Retratos de autores: la preferencia y el permiso de Wikimedia van juntos. -->
          <li class="nb-fila">
            <span class="nb-fila-texto">{texto('permisoFotosAutores')}</span>
            {#if fotosConcedidas}
              <Button variante="contorno" onclick={() => alCambiar('author_photos', false)}>
                {texto('revocar')}
              </Button>
            {:else}
              <Button variante="contorno" onclick={() => alCambiar('author_photos', true)}>
                {texto('autorizar')}
              </Button>
            {/if}
          </li>
        </ul>
      {/if}

      {#each ORDEN_PROPOSITOS.filter((p) => !['metadata', 'lookup', 'ai'].includes(p) && red?.consents.some((c) => c.purpose === p)) as proposito (proposito)}
        <div class="nb-fila">
          <span class="nb-fila-texto">{texto(`proposito-${proposito}`)}</span>
          <Button
            variante="contorno"
            deshabilitado={revocando !== null}
            onclick={() => void revocarFuncion(proposito)}>{texto('revocar')}</Button
          >
        </div>
      {/each}
    {/if}
  </Seccion>
{:else}
  <Seccion titulo={texto('indice')}>
    <p class="nb-ayuda">{texto('indiceAyuda')}</p>

    {#if indice && indice.total > 0}
      <p class="nb-cobertura" role="status">
        <strong>{cifra.format(indice.searchable)}</strong>
        {texto('indiceDe')}
        {cifra.format(indice.total)}
        {texto('indiceCobertura')}
        ({Math.floor((indice.searchable / indice.total) * 100)} %)
      </p>
      <span class="nb-barra-cobertura" aria-hidden="true">
        <span style:width="{(indice.searchable / indice.total) * 100}%"></span>
      </span>
    {/if}

    {#if indice?.pauseReason === 'STORAGE_BUDGET_REACHED' && indice.storage}
      <div class="nb-aviso-indice" role="status">
        <Icon nombre="almacenamiento" tamano={18} />
        <p class="nb-ayuda">
          {texto('indiceSinSitio')}
          <strong>{gigas(indice.storage.derivedBytes)}</strong>,
          {Math.round(indice.storage.percentOfDocuments)} %
          {texto('indiceSinSitioDe')}
          <strong>{gigas(indice.storage.documentsBytes)}</strong>.
          {texto('indiceSinSitioTope')}
          {indice.storage.budgetPercent} %. {texto('indiceSinSitioAbiertos')}
        </p>
      </div>
    {/if}

    <Field etiqueta={texto('indiceTope')} descripcion={texto('indiceTopeAyuda')}>
      {#snippet children({ id, 'aria-describedby': describedby })}
        <div
          class="nb-topes"
          role="radiogroup"
          {id}
          aria-label={texto('indiceTope')}
          aria-describedby={describedby}
        >
          {#each TOPES as tope (tope)}
            <button
              type="button"
              role="radio"
              class="nb-tope"
              aria-checked={numero('derived_budget', 20) === tope}
              onclick={() => alCambiar('derived_budget', tope)}
            >
              {tope} %
              {#if indice?.storage && indice.storage.documentsBytes > 0}
                <span class="nb-tope-detalle">
                  {texto('indiceHasta')}
                  {gigas((indice.storage.documentsBytes * tope) / 100)}
                </span>
              {/if}
            </button>
          {/each}
        </div>
      {/snippet}
    </Field>

    <div class="nb-fila">
      <span class="nb-fila-texto">
        {texto('indicePausar')}
        <span class="nb-ayuda">{texto('indicePausarAyuda')}</span>
      </span>
      <Switch
        etiqueta={texto('indicePausar')}
        activo={indice?.pauseReason === 'USER_PAUSED' || indicePausado}
        alCambiar={(valor) => alPausarIndice?.(valor)}
      />
    </div>

    <p class="nb-ayuda">{texto('indiceRehacerAyuda')}</p>
    <div class="nb-acciones-diagnostico">
      <Button onclick={() => alRehacerIndice?.()}>{texto('indiceRehacer')}</Button>
    </div>
  </Seccion>
{/if}
