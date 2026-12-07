<script lang="ts">
    interface Props {
        action: string;
        token: string;
        text?: string;
        error?: string;
    }

    const MAX = 280;
    let { action, token, text: initial = '', error = '' }: Props = $props();
    // svelte-ignore state_referenced_locally
    let text = $state(initial);
    let length = $derived([...text].length);
</script>

<form method="post" {action}>
    <input type="hidden" name="_token" value={token} autocomplete="off" />
    <textarea name="text" placeholder="What's happening?" bind:value={text}></textarea>
    <div class="row">
        <span class="count" class:over={length > MAX}>{length} / {MAX}</span>
        <span class="error">{error}</span>
        <button type="submit" disabled={!text.trim() || length > MAX}>Chirp</button>
    </div>
</form>
