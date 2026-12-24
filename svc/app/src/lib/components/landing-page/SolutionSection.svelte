<script lang="ts">
import Icon from "@iconify/svelte";
import { Badge, Button, Card, CardContent } from "@lerpz/ui";

const tools = [
    {
        icon: "fa6-regular:comment",
        title: "Think it through",
        name: "Chat",
        description:
            "Ask a question, draft a message, or work through a problem. Keep the conversation and pick it up again.",
        href: "/ai/chats",

        badge: "Available",
    },
    {
        icon: "fa6-regular:image",
        title: "Give it a shape",
        name: "Images",
        description:
            "Turn a few words into a visual direction. Explore a scene, a style or a product, with your creations saved in your gallery.",
        href: "/ai/images",

        badge: "Available",
    },
    {
        icon: "fa6-solid:video",
        title: "Bring it to life",
        name: "Video",
        description:
            "Set the scene and describe the movement. Make a short video and let the render finish while you carry on working.",
        href: "/ai/videos",

        badge: "Beta",
    },
];
</script>

<section
    id="tools"
    class="reveal border-border flex scroll-mt-24 flex-col gap-10 border-t py-16 md:py-24"
>
    <div class="grid gap-6 md:grid-cols-2 md:items-end">
        <div class="flex flex-col gap-4">
            <p class="section-label">01 / From thought to first draft</p>
            <h2 class="section-heading max-w-lg">
                One workspace.<br>Room to explore.
            </h2>
        </div>
        <p
            class="text-muted-foreground max-w-md text-base leading-relaxed md:justify-self-end"
        >
            The same tools and models for everyone in your organisation. Choose
            a starting point and make something of your own.
        </p>
    </div>
    <div class="grid gap-5 md:grid-cols-3">
        {#each tools as tool (tool.name)}
            <Card
                class="surface-interactive bg-card overflow-hidden rounded-2xl"
            >
                <CardContent class="flex flex-1 flex-col gap-5 p-6">
                    <div class="flex items-center justify-between gap-3">
                        <span class="section-label flex items-center gap-2"
                            ><Icon
                                icon={tool.icon}
                                class="size-3.5"
                            />{tool.name}</span
                        >
                        <Badge variant="outline">{tool.badge}</Badge>
                    </div>
                    <h3 class="text-xl font-semibold tracking-tight">
                        {tool.title}
                    </h3>
                    <p
                        class="text-muted-foreground flex-1 text-sm leading-relaxed"
                    >
                        {tool.description}
                    </p>
                    <Button
                        variant="ghost"
                        href={tool.href}
                        class="w-fit px-0 hover:bg-transparent"
                    >
                        Open {tool.name.toLowerCase()}
                        <Icon icon="fa6-solid:arrow-right" class="size-3.5" />
                    </Button>
                </CardContent>
            </Card>
        {/each}
    </div>
    <div
        class="border-border flex flex-col justify-between gap-4 border-y py-6 sm:flex-row sm:items-center"
    >
        <div class="flex flex-col gap-1">
            <h3 class="text-base font-medium">Already have an image?</h3>
            <p class="text-muted-foreground text-sm">
                Ask questions about it with image analysis.
            </p>
        </div>
        <Button variant="outline" href="/ai/images/analysis"
            >Analyse an image
            <Icon icon="fa6-solid:arrow-right" class="size-3.5" /></Button
        >
    </div>
</section>
