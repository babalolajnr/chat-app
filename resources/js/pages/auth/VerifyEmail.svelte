<script lang="ts">
    import { router, useForm, usePage } from '@inertiajs/svelte';
    import type { SharedProps } from '@/types/chat';

    type Props = {
        email: string;
    };

    let { email }: Props = $props();

    const page = usePage<SharedProps>();
    const form = useForm({});

    function resend(event: SubmitEvent) {
        event.preventDefault();
        form.post('/verify-email');
    }
</script>

<svelte:head>
    <title>Verify email</title>
</svelte:head>

<div class="flex min-h-screen items-center justify-center bg-zinc-950 px-4 text-zinc-100">
    <div class="w-full max-w-md rounded-xl border border-zinc-800 bg-zinc-900 p-6 shadow-xl">
        <h1 class="text-xl font-semibold tracking-tight">Verify your email</h1>
        <p class="mt-2 text-sm text-zinc-400">
            Thanks for signing up! Before joining the chat rooms, please verify
            <span class="font-medium text-zinc-200">{email}</span> by clicking the link we sent to your inbox
            (check MailDev at <code class="text-zinc-300">http://localhost:1080</code> in local dev).
        </p>

        {#if page.props.status}
            <div class="mt-4 rounded-lg border border-emerald-800/60 bg-emerald-950/60 px-3 py-2 text-xs text-emerald-300">
                {page.props.status}
            </div>
        {/if}

        <div class="mt-6 flex items-center justify-between gap-3">
            <form onsubmit={resend}>
                <button
                    type="submit"
                    disabled={form.processing}
                    class="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:opacity-50"
                >
                    {form.processing ? 'Sending...' : 'Resend verification email'}
                </button>
            </form>

            <button
                type="button"
                onclick={() => router.post('/logout')}
                class="text-sm text-zinc-400 hover:text-zinc-200"
            >
                Sign out
            </button>
        </div>
    </div>
</div>
