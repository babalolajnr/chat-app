import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import { useConnectionStatus, useEchoPresence } from '@laravel/echo-react';
import { type FormEvent, useEffect, useRef, useState } from 'react';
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

type ShowProps = {
    room: Room;
    rooms: Room[];
    messages: Message[];
    canDelete: boolean;
    stats: {
        rooms: number;
        messages: number;
    };
};

export default function Show({ room, rooms, messages: initialMessages, canDelete, stats }: ShowProps) {
    const { auth } = usePage<SharedProps>().props;
    const currentUser = auth.user;

    const [messages, setMessages] = useState<Message[]>(initialMessages);
    const [onlineMembers, setOnlineMembers] = useState<PresenceMember[]>([]);
    const [typingUsers, setTypingUsers] = useState<Record<number, string>>({});
    const [showNewRoom, setShowNewRoom] = useState(false);

    const feedEndRef = useRef<HTMLDivElement>(null);
    const typingTimeoutsRef = useRef<Record<number, ReturnType<typeof setTimeout>>>({});
    const lastWhisperRef = useRef(0);

    const messageForm = useForm({ body: '' });
    const roomForm = useForm({
        name: '',
        description: '',
        is_private: false,
    });

    useEffect(() => {
        setMessages(initialMessages);
    }, [initialMessages, room.id]);

    useEffect(() => {
        feedEndRef.current?.scrollIntoView({ behavior: 'smooth' });
    }, [messages]);

    const connectionStatus = useConnectionStatus();
    const { channel } = useEchoPresence(`rooms.${room.id}`);

    useEchoPresence<MessageSentPayload>(
        `rooms.${room.id}`,
        'MessageSent',
        (event) => {
            setMessages((prev) => {
                if (prev.some((m) => m.id === event.id)) {
                    return prev;
                }
                return [
                    ...prev,
                    {
                        id: event.id,
                        room_id: event.room_id,
                        user_id: event.user_id,
                        body: event.body,
                        created_at: event.created_at,
                        user_name: event.user_name,
                    },
                ];
            });
        },
        [room.id],
    );

    useEchoPresence<MessageDeletedPayload>(
        `rooms.${room.id}`,
        'MessageDeleted',
        (event) => {
            setMessages((prev) => prev.filter((m) => m.id !== event.id));
        },
        [room.id],
    );

    useEffect(() => {
        const presence = channel();
        if (!presence) {
            return;
        }

        presence
            .here((members: PresenceMember[]) => {
                setOnlineMembers(members);
            })
            .joining((member: PresenceMember) => {
                setOnlineMembers((prev) =>
                    prev.some((existing) => existing.id === member.id) ? prev : [...prev, member],
                );
            })
            .leaving((member: PresenceMember) => {
                setOnlineMembers((prev) => prev.filter((existing) => existing.id !== member.id));
            })
            .listenForWhisper('typing', (event: TypingWhisper) => {
                if (event.id === currentUser?.id) {
                    return;
                }

                setTypingUsers((prev) => ({ ...prev, [event.id]: event.name }));

                const existingTimeout = typingTimeoutsRef.current[event.id];
                if (existingTimeout) {
                    clearTimeout(existingTimeout);
                }
                typingTimeoutsRef.current[event.id] = setTimeout(() => {
                    setTypingUsers((prev) => {
                        const next = { ...prev };
                        delete next[event.id];
                        return next;
                    });
                }, 2500);
            });
    }, [channel, room.id, currentUser?.id]);

    const handleTyping = (value: string) => {
        messageForm.setData('body', value);

        const now = Date.now();
        if (currentUser && now - lastWhisperRef.current > 1000) {
            lastWhisperRef.current = now;
            channel()?.whisper('typing', {
                id: currentUser.id,
                name: currentUser.name,
            });
        }
    };

    const sendMessage = (event: FormEvent) => {
        event.preventDefault();
        if (!messageForm.data.body.trim()) {
            return;
        }

        messageForm.post(`/rooms/${room.id}/messages`, {
            preserveScroll: true,
            onSuccess: () => messageForm.reset('body'),
        });
    };

    const createRoom = (event: FormEvent) => {
        event.preventDefault();
        roomForm.post('/rooms', {
            onSuccess: () => {
                roomForm.reset();
                setShowNewRoom(false);
            },
        });
    };

    const deleteMessage = (messageId: number) => {
        router.delete(`/rooms/${room.id}/messages/${messageId}`, {
            preserveScroll: true,
        });
    };

    const deleteRoom = () => {
        router.delete(`/rooms/${room.id}`);
    };

    const typingNames = Object.values(typingUsers);

    return (
        <>
            <Head title={`#${room.name}`} />
            <div className="flex h-screen bg-zinc-950 text-zinc-100">
                <aside className="flex w-72 shrink-0 flex-col border-r border-zinc-800 bg-zinc-900">
                    <div className="flex items-center justify-between border-b border-zinc-800 px-4 py-3">
                        <div>
                            <h1 className="text-sm font-semibold tracking-tight">Chat</h1>
                            <p className="text-xs text-zinc-400">
                                {stats.rooms} rooms · {stats.messages} messages
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => setShowNewRoom((prev) => !prev)}
                            className="rounded-md border border-zinc-700 px-2 py-1 text-xs font-medium text-zinc-200 hover:bg-zinc-800"
                        >
                            {showNewRoom ? 'Close' : '+ Room'}
                        </button>
                    </div>

                    {showNewRoom && (
                        <form onSubmit={createRoom} className="space-y-2 border-b border-zinc-800 bg-zinc-950/60 p-3">
                            <input
                                type="text"
                                placeholder="Room name"
                                value={roomForm.data.name}
                                onChange={(e) => roomForm.setData('name', e.target.value)}
                                className="w-full rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1.5 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
                                required
                            />
                            {roomForm.errors.name && <p className="text-xs text-red-400">{roomForm.errors.name}</p>}
                            <input
                                type="text"
                                placeholder="Description (optional)"
                                value={roomForm.data.description}
                                onChange={(e) => roomForm.setData('description', e.target.value)}
                                className="w-full rounded border border-zinc-700 bg-zinc-900 px-2.5 py-1.5 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
                            />
                            <label className="flex items-center gap-2 text-xs text-zinc-300">
                                <input
                                    type="checkbox"
                                    checked={roomForm.data.is_private}
                                    onChange={(e) => roomForm.setData('is_private', e.target.checked)}
                                    className="rounded border-zinc-700 bg-zinc-900"
                                />
                                Private room
                            </label>
                            <button
                                type="submit"
                                disabled={roomForm.processing}
                                className="w-full rounded bg-indigo-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-50"
                            >
                                Create room
                            </button>
                        </form>
                    )}

                    <div className="flex-1 overflow-y-auto px-2 py-3">
                        <p className="px-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">Rooms</p>
                        <ul className="mt-1.5 space-y-0.5">
                            {rooms.map((item) => {
                                const isActive = item.id === room.id;
                                return (
                                    <li key={item.id}>
                                        <Link
                                            href={`/rooms/${item.id}`}
                                            className={`flex items-center justify-between rounded-md px-2.5 py-1.5 text-sm transition ${
                                                isActive
                                                    ? 'bg-indigo-600/20 font-medium text-indigo-300'
                                                    : 'text-zinc-300 hover:bg-zinc-800/70'
                                            }`}
                                        >
                                            <span className="truncate">
                                                {item.is_private ? 'lock ' : '# '}
                                                {item.name}
                                            </span>
                                            {typeof item.messages_count === 'number' && (
                                                <span className="text-xs text-zinc-500">{item.messages_count}</span>
                                            )}
                                        </Link>
                                    </li>
                                );
                            })}
                        </ul>

                        <p className="mt-6 px-2 text-xs font-semibold uppercase tracking-wider text-zinc-500">
                            Online ({onlineMembers.length})
                        </p>
                        <ul className="mt-1.5 space-y-1 px-2">
                            {onlineMembers.map((member) => (
                                <li key={member.id} className="flex items-center gap-2 text-xs text-zinc-300">
                                    <span className="h-2 w-2 rounded-full bg-emerald-400" />
                                    <span className="truncate">{member.name}</span>
                                </li>
                            ))}
                        </ul>
                    </div>

                    <div className="flex items-center justify-between border-t border-zinc-800 px-4 py-3">
                        <span className="truncate text-sm font-medium text-zinc-200">{currentUser?.name}</span>
                        <div className="flex items-center gap-3">
                            <Link href="/settings/profile" className="text-xs text-zinc-400 hover:text-zinc-200">
                                Settings
                            </Link>
                            <button
                                type="button"
                                onClick={() => router.post('/logout')}
                                className="text-xs text-zinc-400 hover:text-zinc-200"
                            >
                                Sign out
                            </button>
                        </div>
                    </div>
                </aside>

                <main className="flex flex-1 flex-col">
                    <header className="flex items-center justify-between border-b border-zinc-800 px-6 py-3">
                        <div>
                            <div className="flex items-center gap-2">
                                <h2 className="text-base font-semibold">#{room.name}</h2>
                                <span
                                    className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium ${
                                        connectionStatus === 'connected'
                                            ? 'bg-emerald-950/80 text-emerald-400'
                                            : 'bg-amber-950/80 text-amber-400'
                                    }`}
                                >
                                    <span
                                        className={`h-1.5 w-1.5 rounded-full ${
                                            connectionStatus === 'connected' ? 'bg-emerald-400' : 'bg-amber-400'
                                        }`}
                                    />
                                    {connectionStatus}
                                </span>
                            </div>
                            {room.description && <p className="text-xs text-zinc-400">{room.description}</p>}
                        </div>
                        {canDelete && (
                            <button
                                type="button"
                                onClick={deleteRoom}
                                className="rounded border border-red-900/60 px-2.5 py-1 text-xs text-red-400 hover:bg-red-950/60"
                            >
                                Delete room
                            </button>
                        )}
                    </header>

                    <div className="flex-1 space-y-4 overflow-y-auto px-6 py-4">
                        {messages.length === 0 ? (
                            <p className="text-sm text-zinc-500">No messages yet. Say hello!</p>
                        ) : (
                            messages.map((message) => {
                                const authorName = message.user?.name ?? message.user_name ?? 'Unknown';
                                const isOwn = message.user_id === currentUser?.id;
                                const canDeleteMessage = isOwn || room.owner_id === currentUser?.id;

                                return (
                                    <div key={message.id} className="group flex items-start gap-3">
                                        <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-zinc-800 text-xs font-semibold text-zinc-200">
                                            {authorName.slice(0, 2).toUpperCase()}
                                        </div>
                                        <div className="min-w-0 flex-1">
                                            <div className="flex items-baseline gap-2">
                                                <span className="text-sm font-semibold text-zinc-100">
                                                    {authorName}
                                                </span>
                                                <span className="text-xs text-zinc-500">
                                                    {new Date(message.created_at).toLocaleTimeString([], {
                                                        hour: '2-digit',
                                                        minute: '2-digit',
                                                    })}
                                                </span>
                                                {canDeleteMessage && (
                                                    <button
                                                        type="button"
                                                        onClick={() => deleteMessage(message.id)}
                                                        className="ml-auto hidden text-xs text-zinc-500 hover:text-red-400 group-hover:inline"
                                                    >
                                                        Delete
                                                    </button>
                                                )}
                                            </div>
                                            <p className="mt-0.5 whitespace-pre-wrap break-words text-sm text-zinc-300">
                                                {message.body}
                                            </p>
                                        </div>
                                    </div>
                                );
                            })
                        )}
                        <div ref={feedEndRef} />
                    </div>

                    <footer className="border-t border-zinc-800 px-6 py-3">
                        <div className="mb-1.5 h-4 text-xs text-zinc-400">
                            {typingNames.length > 0 &&
                                `${typingNames.join(', ')} ${typingNames.length === 1 ? 'is' : 'are'} typing...`}
                        </div>
                        <form onSubmit={sendMessage} className="flex gap-2">
                            <input
                                type="text"
                                placeholder={`Message #${room.name} (use @name to mention)`}
                                value={messageForm.data.body}
                                onChange={(e) => handleTyping(e.target.value)}
                                className="flex-1 rounded-lg border border-zinc-700 bg-zinc-900 px-3.5 py-2 text-sm text-zinc-100 placeholder:text-zinc-500 focus:border-indigo-500 focus:outline-none"
                            />
                            <button
                                type="submit"
                                disabled={messageForm.processing}
                                className="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:opacity-50"
                            >
                                Send
                            </button>
                        </form>
                        {messageForm.errors.body && (
                            <p className="mt-1 text-xs text-red-400">{messageForm.errors.body}</p>
                        )}
                    </footer>
                </main>
            </div>
        </>
    );
}
