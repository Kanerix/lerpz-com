<script lang="ts">
import { cn } from "@lerpz/ui/lib/utils";
import DOMPurify from "dompurify";
import { browser } from "$app/environment";
import { renderMarkdown } from "./markdown.js";

let {
    content = "",
    class: className = "",
}: { content?: string; class?: string } = $props();

let html = $derived.by(() => {
    if (!browser) return null;
    return DOMPurify.sanitize(renderMarkdown(content));
});
</script>

{#if html !== null}
    <div class={cn("markdown-body", className)}>{@html html}</div>
{:else}
    <div class={cn("markdown-body whitespace-pre-wrap", className)}>
        {content}
    </div>
{/if}

<style>
.markdown-body > :global(* + *) {
    margin-top: 0.875rem;
}

.markdown-body :global(h1),
.markdown-body :global(h2),
.markdown-body :global(h3) {
    font-weight: 600;
    line-height: 1.3;
}
.markdown-body :global(h1) {
    font-size: 1.25rem;
}
.markdown-body :global(h2) {
    font-size: 1.125rem;
}
.markdown-body :global(h3) {
    font-size: 1rem;
}

.markdown-body :global(ul),
.markdown-body :global(ol) {
    padding-left: 1.25rem;
}
.markdown-body :global(ul) {
    list-style: disc;
}
.markdown-body :global(ol) {
    list-style: decimal;
}

.markdown-body :global(code) {
    background: var(--muted);
    border-radius: 0.25rem;
    padding: 0.1rem 0.3rem;
    font-size: 0.85em;
}

.markdown-body :global(pre) {
    background: var(--muted);
    border: 1px solid var(--border);
    border-radius: 0.875rem;
    padding: 1rem 1.25rem;
    overflow-x: auto;
}

.markdown-body :global(pre code) {
    background: transparent;
    padding: 0;
}

.markdown-body :global(blockquote) {
    border-left: 3px solid var(--border);
    padding-left: 0.75rem;
    color: var(--muted-foreground);
}

.markdown-body :global(a) {
    color: var(--primary);
    text-decoration: underline;
}

.markdown-body :global(table) {
    border-collapse: collapse;
    width: 100%;
}
.markdown-body :global(th),
.markdown-body :global(td) {
    border: 1px solid var(--border);
    padding: 0.35rem 0.6rem;
    text-align: left;
}

.markdown-body :global(hr) {
    border: none;
    border-top: 1px solid var(--border);
}

.markdown-body :global(.hljs) {
    color: var(--foreground);
    background: transparent;
}
.markdown-body :global(.hljs-comment),
.markdown-body :global(.hljs-quote) {
    color: var(--muted-foreground);
    font-style: italic;
}
.markdown-body :global(.hljs-keyword),
.markdown-body :global(.hljs-selector-tag),
.markdown-body :global(.hljs-deletion) {
    color: var(--chart-3);
}
.markdown-body :global(.hljs-string),
.markdown-body :global(.hljs-meta .hljs-string),
.markdown-body :global(.hljs-regexp),
.markdown-body :global(.hljs-addition) {
    color: var(--chart-2);
}
.markdown-body :global(.hljs-number),
.markdown-body :global(.hljs-literal),
.markdown-body :global(.hljs-variable),
.markdown-body :global(.hljs-template-variable),
.markdown-body :global(.hljs-attr),
.markdown-body :global(.hljs-attribute) {
    color: var(--primary);
}
.markdown-body :global(.hljs-title),
.markdown-body :global(.hljs-title.function_),
.markdown-body :global(.hljs-section) {
    color: var(--chart-4);
}
.markdown-body :global(.hljs-built_in),
.markdown-body :global(.hljs-type),
.markdown-body :global(.hljs-title.class_),
.markdown-body :global(.hljs-meta) {
    color: var(--chart-5);
}
.markdown-body :global(.hljs-name),
.markdown-body :global(.hljs-symbol),
.markdown-body :global(.hljs-bullet) {
    color: var(--chart-2);
}
.markdown-body :global(.hljs-emphasis) {
    font-style: italic;
}
.markdown-body :global(.hljs-strong) {
    font-weight: 600;
}

.markdown-body :global(li + li) {
    margin-top: 0.35rem;
}

.markdown-body :global(a:focus-visible) {
    outline: 3px solid var(--ring);
    outline-offset: 3px;
    border-radius: 0.125rem;
}

.markdown-body :global(table) {
    display: block;
    max-width: 100%;
    overflow-x: auto;
}
</style>
