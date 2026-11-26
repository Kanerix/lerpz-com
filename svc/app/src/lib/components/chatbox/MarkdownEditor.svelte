<script lang="ts">
import { cn } from "@lerpz/ui/lib/utils";
import { Editor, Extension } from "@tiptap/core";
import { Placeholder } from "@tiptap/extensions";
import { Markdown } from "@tiptap/markdown";
import StarterKit from "@tiptap/starter-kit";
import { untrack } from "svelte";

let {
    value = "",
    onChange,
    onEnter,
    disabled = false,
    placeholder = "",
    autofocus = false,
    class: className = "",
}: {
    value?: string;
    onChange?: (markdown: string) => void;
    onEnter?: () => void;
    disabled?: boolean;
    placeholder?: string;
    autofocus?: boolean;
    class?: string;
} = $props();

let element = $state<HTMLDivElement | null>(null);
let editor = $state<Editor | null>(null);

let lastSynced = untrack(() => value);

const handlers = untrack(() => ({ onChange, onEnter }));
$effect(() => {
    handlers.onChange = onChange;
    handlers.onEnter = onEnter;
});

const SubmitOnEnter = Extension.create({
    name: "submitOnEnter",
    addKeyboardShortcuts() {
        return {
            "Mod-Enter": () => {
                handlers.onEnter?.();
                return true;
            },
            Enter: ({ editor }) => {
                if (editor.isActive("codeBlock")) {
                    return false;
                }
                handlers.onEnter?.();
                return true;
            },
        };
    },
});

$effect(() => {
    const el = element;
    if (!el) return;

    const instance = new Editor({
        element: el,
        editable: !untrack(() => disabled),
        autofocus: untrack(() => autofocus) ? "end" : false,
        content: untrack(() => value),
        contentType: "markdown",
        extensions: [
            StarterKit,
            Markdown.configure({
                markedOptions: { gfm: true },
            }),
            Placeholder.configure({
                placeholder: untrack(() => placeholder),
            }),
            SubmitOnEnter,
        ],
        editorProps: {
            attributes: {
                class: "markdown-editor rounded-md focus-visible:outline-2 focus-visible:outline-ring",
                role: "textbox",
                "aria-label": "Message",
                "aria-multiline": "true",
            },
            // Parse pasted plain text as markdown so fenced code blocks, lists,
            // etc. become real nodes instead of escaped paragraphs.
            handlePaste: (view, event) => {
                const clipboard = event.clipboardData;
                if (!clipboard) return false;
                // Inside a code block, paste literally (no markdown parsing).
                if (view.state.selection.$head.parent.type.spec.code) {
                    return false;
                }
                // Defer to the default handler when richer HTML is available.
                if (clipboard.types.includes("text/html")) return false;
                const text = clipboard.getData("text/plain");
                if (!text.trim()) return false;
                editor?.commands.insertContent(text, {
                    contentType: "markdown",
                });
                return true;
            },
        },
        onUpdate: ({ editor }) => {
            const markdown = editor.markdown?.serialize(editor.getJSON()) ?? "";
            lastSynced = markdown;
            handlers.onChange?.(markdown);
        },
    });

    editor = instance;
    return () => {
        instance.destroy();
        editor = null;
    };
});

$effect(() => {
    const next = value;
    const instance = editor;
    if (!instance) return;
    if (next === lastSynced) return;
    lastSynced = next;
    instance.commands.setContent(next, { contentType: "markdown" });
});

$effect(() => {
    editor?.setEditable(!disabled);
    editor?.view.dom.setAttribute("aria-disabled", String(disabled));
});
</script>

<div bind:this={element} class={cn("markdown-editor-root", className)}></div>

<style>
.markdown-editor-root :global(.markdown-editor) {
    min-height: 2.5rem;
    max-height: 40vh;
    overflow-y: auto;
    font-size: 1rem;
    line-height: 1.6;
    word-break: break-word;

}


/* Placeholder shown on the first empty block. */
.markdown-editor-root :global(.markdown-editor p.is-editor-empty:first-child::before) {
    content: attr(data-placeholder);
    color: var(--muted-foreground);
    float: left;
    height: 0;
    pointer-events: none;
}

.markdown-editor-root :global(.markdown-editor > * + *) {
    margin-top: 0.5rem;
}

.markdown-editor-root :global(.markdown-editor h1),
.markdown-editor-root :global(.markdown-editor h2),
.markdown-editor-root :global(.markdown-editor h3) {
    font-weight: 600;
    line-height: 1.3;
}

.markdown-editor-root :global(.markdown-editor h1) {
    font-size: 1.25rem;
}
.markdown-editor-root :global(.markdown-editor h2) {
    font-size: 1.125rem;
}
.markdown-editor-root :global(.markdown-editor h3) {
    font-size: 1rem;
}

.markdown-editor-root :global(.markdown-editor ul),
.markdown-editor-root :global(.markdown-editor ol) {
    padding-left: 1.25rem;
}
.markdown-editor-root :global(.markdown-editor ul) {
    list-style: disc;
}
.markdown-editor-root :global(.markdown-editor ol) {
    list-style: decimal;
}

.markdown-editor-root :global(.markdown-editor code) {
    background: var(--muted);
    border-radius: 0.25rem;
    padding: 0.1rem 0.3rem;
    font-size: 0.85em;
}

.markdown-editor-root :global(.markdown-editor pre) {
    background: var(--muted);
    border-radius: 0.5rem;
    padding: 0.75rem 1rem;
    overflow-x: auto;
}
.markdown-editor-root :global(.markdown-editor pre code) {
    background: transparent;
    padding: 0;
}

.markdown-editor-root :global(.markdown-editor blockquote) {
    border-left: 3px solid var(--border);
    padding-left: 0.75rem;
    color: var(--muted-foreground);
}

.markdown-editor-root :global(.markdown-editor a) {
    color: var(--primary);
    text-decoration: underline;
}
.markdown-editor-root :global(.markdown-editor[contenteditable="false"]) {
    cursor: wait;
    opacity: 0.6;
}
</style>
