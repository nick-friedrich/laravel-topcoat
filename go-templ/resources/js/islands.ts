// Islands: the server renders every page as HTML with Templ. An element with
// data-island="Name" gets the Svelte component resources/js/islands/Name.svelte,
// with the JSON in data-props as its props. Svelte and each component are their own
// chunks, so a page without islands downloads only this file.
import type { Component } from 'svelte';

const islands = import.meta.glob<{ default: Component<Record<string, unknown>> }>('./islands/*.svelte');
const elements = document.querySelectorAll<HTMLElement>('[data-island]');

if (elements.length > 0) {
    const { mount } = await import('svelte');
    for (const el of elements) {
        const load = islands[`./islands/${el.dataset.island}.svelte`];
        if (!load) {
            console.error(`No island named ${el.dataset.island}`);
            continue;
        }
        void load().then(({ default: island }) => {
            el.replaceChildren();
            mount(island, { target: el, props: JSON.parse(el.dataset.props ?? '{}') });
        });
    }
}
