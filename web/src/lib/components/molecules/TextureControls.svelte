<script lang="ts">
    import { loadTexture, setTextureSource } from "$lib/converter";
    import { textureFile, TextureSource, textureSource } from "$lib/stores";
    import Button from "../atoms/Button.svelte";
    import Select from "../atoms/Select.svelte";

    const sourceOptions = [
        { value: TextureSource.Processed, label: "Processed image (default)" },
        { value: TextureSource.Original, label: "Original image" },
        { value: TextureSource.File, label: "Another image" },
    ];

    let fileInput: HTMLInputElement;

    function handleFileSelect(e: Event) {
        const target = e.target as HTMLInputElement;
        const file = target.files?.[0];
        if (file) {
            loadTexture(file);
        }
        target.value = "";
    }
</script>

<Select
    label="Colors from"
    value={$textureSource}
    options={sourceOptions}
    onchange={(v) => setTextureSource(v as TextureSource)}
/>

{#if $textureSource === TextureSource.File}
    <div class="texture-file">
        <Button size="sm" onclick={() => fileInput.click()}>
            Choose image
        </Button>
        <span class="texture-file__name" title={$textureFile?.name}>
            {$textureFile?.name ?? "No image chosen"}
        </span>
    </div>

    <input
        type="file"
        accept="image/*"
        bind:this={fileInput}
        onchange={handleFileSelect}
        style="display: none;"
    />
{/if}

<style>
    .texture-file {
        display: flex;
        align-items: center;
        gap: var(--spacing-sm);
    }

    .texture-file__name {
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
        font-size: var(--font-xs);
        color: var(--text-secondary);
    }
</style>
