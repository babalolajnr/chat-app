<script lang="ts">
    import { Link, router, useForm, usePage } from '@inertiajs/svelte';
    import { echo } from '@/lib/echo';
    import type { Message, Room, SharedProps } from '@/types/chat';

    type PresenceMember = {
        id: number;
        name: string;
    };

    type MessageSentPayload = {
        id: number;
        room_id: number;
        room_name: string;
        user_id: number;
        user_name: string;
        body: string;
        created_at: string;
    };

    type MessageDeletedPayload = {
        id: number;
        room_id: number;
    };

    type TypingWhisper = {
        id: number;
        name: string;
    };

    type Props = {
        room: Room;
        rooms: Room[];
        messages: Message[];
        canDelete: boolean;
        stats: {
            rooms: number;
            messages: number;
        };
    };

    let { room, rooms, messages: initialMessages, canDelete, stats }: Props = $props();

    const page = usePage<SharedProps>();
    let currentUser = $derived(page.props.auth.user);

    let messages = $state<Message[]>([]);
    let onlineMembers = $state<PresenceMember[]>([]);
    let typingUsers = $state<Record<number, string>>({});
    let showNewRoom = $state(false);
    let connectionStatus = $state<string>('connecting');

    let feedEndEl = $state<HTMLDivElement | null>(null);
    const typingTimeouts: Record<number, ReturnType<typeof setTimeout>> = {};
    let lastWhisper = 0;

    const messageForm = useForm({ body: '' });
    const roomForm = useForm({
        name: '',
        description: '',
        is_private: false,
    });

    $effect(() => {
        messages = initialMessages;
    });

    $effect(() => {
        if (messages.length >= 0) {
            feedEndEl?.scrollIntoView({ behavior: 'smooth' });
        }
    });

    $effect(() => {
        const pusher = (echo.connector as { pusher?: { connection?: { state: string; bind: (event: string, cb: (states: { current: string }) => void) => void; unbind: (event: string, cb: (states: { current: string }) => void) => void } } }).pusher;
        const connection = pusher?.connection;
        if (!connection) {
            return;
        }

        connectionStatus = connection.state;
        const onStateChange = (states: { current: string }) => {
            connectionStatus = states.current;
        };

        connection.bind('state_change', onStateChange);
        return () => {
            connection.unbind('state_change', onStateChange);
        };
    });

    $effect(() => {
        const channelName = `rooms.${room.id}`;
        const presence = echo.join(channelName);

        presence
            .here((members: PresenceMember[]) => {
                onlineMembers = members;
            })
            .joining((member: PresenceMember) => {
                if (!onlineMembers.some((existing) => existing.id === member.id)) {
                    onlineMembers = [...onlineMembers, member];
                }
            })
            .leaving((member: PresenceMember) => {
                onlineMembers = onlineMembers.filter((existing) => existing.id !== member.id);
            })
            .listen('MessageSent', (event: MessageSentPayload) => {
                if (messages.some((m) => m.id === event.id)) {
                    return;
                }
                messages = [
                    ...messages,
                    {
                        id: event.id,
                        room_id: event.room_id,
                        user_id: event.user_id,
                        body: event.body,
                        created_at: event.created_at,
                        user_name: event.user_name,
                    },
                ];
            })
            .listen('MessageDeleted', (event: MessageDeletedPayload) => {
                messages = messages.filter((m) => m.id !== event.id);
            })
            .listenForWhisper('typing', (event: TypingWhisper) => {
                if (event.id === currentUser?.id) {
                    return;
                }

                typingUsers = { ...typingUsers, [event.id]: event.name };

                const existingTimeout = typingTimeouts[event.id];
                if (existingTimeout) {
                    clearTimeout(existingTimeout);
                }
                typingTimeouts[event.id] = setTimeout(() => {
                    const next = { ...typingUsers };
                    delete next[event.id];
                    typingUsers = next;
                }, 2500);
            });

        return () => {
            echo.leave(channelName);
        };
    });

    function handleTyping() {
        const now = Date.now();
        if (currentUser && now - lastWhisper > 1000) {
            lastWhisper = now;
            echo.join(`rooms.${room.id}`).whisper('typing', {
                id: currentUser.id,
                name: currentUser.name,
            });
        }
    }

    function sendMessage(event: SubmitEvent) {
        event.preventDefault();
        if (!messageForm.body.trim()) {
            return;
        }

        messageForm.post(`/rooms/${room.id}/messages`, {
            preserveScroll: true,
            onSuccess: () => messageForm.reset('body'),
        });
    }

    function createRoom(event: SubmitEvent) {
        event.preventDefault();
        roomForm.post('/rooms', {
            onSuccess: () => {
                roomForm.reset();
                showNewRoom = false;
            },
        });
    }

    function deleteMessage(messageId: number) {
        router.delete(`/rooms/${room.id}/messages/${messageId}`, {
            preserveScroll: true,
        });
    }

    function deleteRoom() {
        router.delete(`/rooms/${room.id}`);
    }

    let typingNames = $derived(Object.values(typingUsers));
</script>

<svelte:head>
    <title>#{room.name}</title>
</svelte:head>

<div class="flex h-screen bg-zinc-950 text-zinc-100">
    <aside class="flex w-72 shrink-0 flex-col border-r border-zinc-800 bg-zinc-900">
        <div class="flex items-center justify-between border-b border-zinc-800 px-4 py-3">
            <div>
                <h1 class="text-sm font-semibold tracking-tight">Chat</h1>
                <p class="text-xs text-zinc-400">
                    {stats.rooms} rooms · {stats.messages} messages
                </p>
            </div>
            <button
                type="button"
                onclick={() => (showNewRoom = !showNewRoom)}
                class="rounded-md border border-zinc-700 px-2 py-1 text-xs font-medium text-zinc-200 hover:bg-zinc-800"
            >
                {showNewRoom ? 'Close' : '+ Room'}
            </button>
        </div>

        {#if showNewRoom}
            <form onsubmit={createRoom} class="space-y-2 border-b border-zinc-800 bg-zinc-950/60 p-3">
                <input
                    type="text"
                    placeholder="Room name"
                    bind:value={roomForm.name}
                    class="w-full rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1.5 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
                    required
                />
                {#if roomForm.errors.name}
                    <p class="text-xs text-red-400">{roomForm.errors.name}</p>
                {/if}
                <input
                    type="text"
                    placeholder="Description (optional)"
                    bind:value={roomForm.description}
                    class="w-full rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1.5 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
                />
                <label class="flex items-center gap-2 text-xs text-zinc-300">
                    <input
                        type="checkbox"
                        bind:checked={roomForm.is_private}
                        class="rounded border-zinc-700 bg-zinc-900"
                    />
                    Private room
                </label>
                <button
                    type="submit"
                    disabled={roomForm.processing}
                    class="w-full rounded bg-indigo-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-50"
                >
                    Create room
                </button>
            </form>
        {/if}

        <div class="flex-1 overflow-y-auto px-2 py-3">
            <p class="px-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">Rooms</p>
            <ul class="mt-1.5 space-y-0.5">
                {#each rooms as item (item.id)}
                    {@const isActive = item.id === room.id}
                    <li>
                        <Link
                            href={`/rooms/${item.id}`}
                            class={`flex items-center justify-between rounded-md px-2.5 py-1.5 text-sm transition ${
                                isActive
                                    ? 'bg-indigo-600/20 font-medium text-indigo-300'
                                    : 'text-zinc-300 hover:bg-zinc-800/70'
                            }`}
                        >
                            <span class="truncate">
                                {item.is_private ? 'lock ' : '# '}
                                {item.name}
                            </span>
                            {#if typeof item.messages_count === 'number'}
                                <span class="text-xs text-zinc-500">{item.messages_count}</span>
                            {/if}
                        </Link>
                    </li>
                {/each}
            </ul>

            <p class="mt-6 px-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">
                Online ({onlineMembers.length})
            </p>
            <ul class="mt-1.5 space-y-1 px-2">
                {#each onlineMembers as member (member.id)}
                    <li class="flex items-center gap-2 text-xs text-zinc-300">
                        <span class="h-2 w-2 rounded-full bg-emerald-400"></span>
                        <span class="truncate">{member.name}</span>
                    </li>
                {/each}
            </ul>
        </div>

        <div class="flex items-center justify-between border-t border-zinc-800 px-4 py-3">
            <span class="truncate text-sm font-medium text-zinc-200">{currentUser?.name}</span>
            <div class="flex items-center gap-3">
                <Link href="/settings/profile" class="text-xs text-zinc-400 hover:text-zinc-200">
                    Settings
                </Link>
                <button
                    type="button"
                    onclick={() => router.post('/logout')}
                    class="text-xs text-zinc-400 hover:text-zinc-200"
                >
                    Sign out
                </button>
            </div>
        </div>
    </aside>

    <main class="flex flex-1 flex-col">
        <header class="flex items-center justify-between border-b border-zinc-800 px-6 py-3">
            <div>
                <div class="flex items-center gap-2">
                    <h2 class="text-base font-semibold">#{room.name}</h2>
                    <span
                        class={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium ${
                            connectionStatus === 'connected'
                                ? 'bg-emerald-950/80 text-emerald-400'
                                : 'bg-amber-950/80 text-amber-400'
                        }`}
                    >
                        <span
                            class={`h-1.5 w-1.5 rounded-full ${
                                connectionStatus === 'connected' ? 'bg-emerald-400' : 'bg-amber-400'
                            }`}
                        ></span>
                        {connectionStatus}
                    </span>
                </div>
                {#if room.description}
                    <p class="text-xs text-zinc-400">{room.description}</p>
                {/if}
            </div>
            {#if canDelete}
                <button
                    type="button"
                    onclick={deleteRoom}
                    class="rounded border border-red-900/60 px-2.5 py-1 text-xs text-red-400 hover:bg-red-950/60"
                >
                    Delete room
                </button>
            {/if}
        </header>

        <div class="flex-1 space-y-4 overflow-y-auto px-6 py-4">
            {#if messages.length === 0}
                <p class="text-sm text-zinc-500">No messages yet. Say hello!</p>
            {:else}
                {#each messages as message (message.id)}
                    {@const authorName = message.user?.name ?? message.user_name ?? 'Unknown'}
                    {@const isOwn = message.user_id === currentUser?.id}
                    {@const canDeleteMessage = isOwn || room.owner_id === currentUser?.id}
                    <div class="group flex items-start gap-3">
                        <div
                            class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-zinc-800 text-xs font-semibold text-zinc-200"
                        >
                            {authorName.slice(0, 2).toUpperCase()}
                        </div>
                        <div class="min-w-0 flex-1">
                            <div class="flex items-baseline gap-2">
                                <span class="text-sm font-semibold text-zinc-100">{authorName}</span>
                                <span class="text-xs text-zinc-500">
                                    {new Date(message.created_at).toLocaleTimeString([], {
                                        hour: '2-digit',
                                        minute: '2-digit',
                                    })}
                                </span>
                                {#if canDeleteMessage}
                                    <button
                                        type="button"
                                        onclick={() => deleteMessage(message.id)}
                                        class="ml-auto hidden text-xs text-zinc-500 hover:text-red-400 group-hover:inline"
                                    >
                                        Delete
                                    </button>
                                {/if}
                            </div>
                            <p class="mt-0.5 whitespace-pre-wrap break-words text-sm text-zinc-300">
                                {message.body}
                            </p>
                        </div>
                    </div>
                {/each}
            {/if}
            <div bind:this={feedEndEl}></div>
        </div>

        <footer class="border-t border-zinc-800 px-6 py-3">
            <div class="mb-1.5 h-4 text-xs text-zinc-400">
                {#if typingNames.length > 0}
                    {typingNames.join(', ')} {typingNames.length === 1 ? 'is' : 'are'} typing...
                {/if}
            </div>
            <form onsubmit={sendMessage} class="flex gap-2">
                <input
                    type="text"
                    placeholder={`Message #${room.name} (use @name to mention)`}
                    bind:value={messageForm.body}
                    oninput={handleTyping}
                    class="flex-1 rounded-lg border border-zinc-700 bg-zinc-900 px-3.5 py-2 text-sm text-zinc-100 placeholder:text-zinc-500 focus:border-indigo-500 focus:outline-none"
                />
                <button
                    type="submit"
                    disabled={messageForm.processing}
                    class="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:opacity-50"
                >
                    Send
                </button>
            </form>
            {#if messageForm.errors.body}
                <p class="mt-1 text-xs text-red-400">{messageForm.errors.body}</p>
            {/if}
        </footer>
    </main>
</div>
