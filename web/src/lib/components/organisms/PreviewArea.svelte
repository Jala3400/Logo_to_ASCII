<script lang="ts">
    import { loadFile } from "$lib/converter";
    import {
        errorMessage,
        FileType,
        fileType,
        isConverting,
        previewZoom,
        showResult,
        viewMode,
        wasmReady,
    } from "$lib/stores";
    import { onMount } from "svelte";
    import GifControls from "../molecules/GifControls.svelte";
    import PreviewOverlay from "./PreviewOverlay.svelte";
    import PreviewSideBySide from "./PreviewSideBySide.svelte";

    const VIEWS = {
        "side-by-side": PreviewSideBySide,
        overlay: PreviewOverlay,
    } as const;

    let ViewComponent = $derived(VIEWS[$viewMode as keyof typeof VIEWS]);

    let dragover = $state(false);
    let editorActive = $state(false);
    let fileInput: HTMLInputElement;

    onMount(() => {
        function handleKeydown(e: KeyboardEvent) {
            if (!editorActive || !e.ctrlKey || e.key !== "0") return;

            e.preventDefault();
            previewZoom.set(1);
        }

        window.addEventListener("keydown", handleKeydown);
        return () => window.removeEventListener("keydown", handleKeydown);
    });

    function handleDrop(e: DragEvent) {
        e.preventDefault();
        dragover = false;
        if (!$wasmReady) return;

        const file = e.dataTransfer?.files[0];
        if (!file) return;

        loadFile(file);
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

        if (!file) {
            target.value = "";
            return;
        }

        loadFile(file);

        target.value = "";
    }

    function openFilePicker() {
        if ($wasmReady) fileInput.click();
    }

    function handleWheel(e: WheelEvent) {
        if (!e.ctrlKey || !$showResult) return;

        e.preventDefault();
        const direction = e.deltaY > 0 ? -1 : 1;
        previewZoom.set(
            Math.min(10, Math.max(0.2, $previewZoom + direction * 0.1)),
        );
    }
</script>

<main
    class="preview"
    class:preview--dragover={dragover}
    ondrop={handleDrop}
    ondragover={handleDragOver}
    ondragleave={handleDragLeave}
>
    {#if $errorMessage}
        <div class="preview__error">
            <span>⚠️</span>
            <span>{$errorMessage}</span>
        </div>
    {/if}

    {#if !$wasmReady}
        <div class="preview__empty">
            <span class="preview__spinner">⏳</span>
            <p>Loading WASM module...</p>
        </div>
    {:else if $isConverting}
        <div class="preview__empty">
            <span class="preview__spinner">⏳</span>
            <p>
                Converting {$fileType === FileType.Image ? "image" : "gif"}...
            </p>
        </div>
    {:else if !$showResult}
        <div
            class="preview__empty"
            onclick={openFilePicker}
            role="button"
            tabindex="0"
            onkeydown={(e) => e.key === "Enter" && openFilePicker()}
        >
            <span class="preview__empty-icon">🖼️</span>
            <p class="preview__empty-title">Drop an image/gif here</p>
            <p class="preview__empty-hint">or click to browse</p>
        </div>
    {:else}
        <div
            class="preview__content"
            role="region"
            aria-label="Preview editor"
            onwheel={handleWheel}
            onmouseenter={() => (editorActive = true)}
            onmouseleave={() => (editorActive = false)}
        >
            <ViewComponent />
        </div>

        {#if $fileType === FileType.Gif}
            <div id="preview__gif-controls">
                <GifControls />
            </div>
        {/if}
    {/if}

    <input
        type="file"
        accept="image/*"
        bind:this={fileInput}
        onchange={handleFileSelect}
        style="display: none;"
    />
</main>

<style>
    .preview {
        flex: 1;
        display: flex;
        flex-direction: column;
        overflow: hidden;
        gap: var(--spacing-sm);
        padding: var(--spacing-md);
        padding-bottom: var(--spacing-xs);
        background-color: var(--bg-primary);
        position: relative;
        transition: border-color 0.2s ease;
        border: 2px solid transparent;
    }

    .preview--dragover {
        border-color: var(--accent);
        background-color: rgba(0, 255, 170, 0.05); /* Assuming teal accent */
    }

    /* Empty state */
    .preview__empty {
        flex: 1;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        gap: var(--spacing-sm);
        color: var(--text-muted);
        cursor: pointer;
        padding: var(--spacing-xl);
        border: 2px dashed transparent;
        transition: all 0.2s ease;
    }

    .preview:not(.preview--dragover) .preview__empty:hover {
        border-color: var(--border);
        background-color: rgba(255, 255, 255, 0.02);
    }

    .preview__empty-icon {
        font-size: 3rem;
        opacity: 0.5;
    }

    .preview__spinner {
        font-size: 2rem;
        animation: spin 1s linear infinite;
    }

    @keyframes spin {
        from {
            transform: rotate(0deg);
        }
        to {
            transform: rotate(360deg);
        }
    }

    .preview__empty-title {
        font-size: var(--font-lg);
        color: var(--text-secondary);
    }

    .preview__empty-hint {
        font-size: var(--font-sm);
    }

    /* Error */
    .preview__error {
        display: flex;
        align-items: center;
        gap: var(--spacing-sm);
        padding: var(--spacing-sm) var(--spacing-md);
        background-color: oklch(20% 0.05 20);
        color: var(--error);
        font-size: var(--font-sm);
        border-bottom: 1px solid var(--error);
    }

    /* Content area */
    .preview__content {
        flex: 1;
        overflow: hidden;
    }

    #preview__gif-controls {
        display: flex;
        justify-content: center;
    }
</style>
