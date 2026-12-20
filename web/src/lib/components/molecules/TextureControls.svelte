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

    let dragover = $state(false);
    let fileInput: HTMLInputElement;

    function handleDrop(e: DragEvent) {
        e.preventDefault();
        dragover = false;

        const file = e.dataTransfer?.files[0];
        if (!file) return;

        loadTexture(file);
    }

    function handleDragOver(e: DragEvent) {
        e.preventDefault();
        dragover = true;
    }

    function handleDragLeave() {
        dragover = false;
    }

    function handleFileSelect(e: Event) {
        const target = e.target as HTMLInputElement;
        const file = target.files?.[0];
        if (file) {
            loadTexture(file);
        }
        target.value = "";
    }
</script>

<!-- A file can be dropped here with any option selected -->
<div
    class="texture"
    class:texture--dragover={dragover}
    role="group"
    aria-label="Texture"
    ondrop={handleDrop}
    ondragover={handleDragOver}
    ondragleave={handleDragLeave}
>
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
                {$textureFile?.name ?? "or drop it here"}
            </span>
        </div>
    {/if}

    <input
        type="file"
        accept="image/*"
        bind:this={fileInput}
        onchange={handleFileSelect}
        style="display: none;"
    />
</div>

<style>
    .texture {
        display: flex;
        flex-direction: column;
        gap: var(--spacing-md);
        border-radius: var(--radius-md);
    }

    .texture--dragover {
        outline: 2px dashed var(--accent);
        outline-offset: var(--spacing-xs);
    }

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
