<script lang="ts">
    import { Link, useForm, usePage } from '@inertiajs/svelte';
    import type { SharedProps } from '@/types/chat';

    const page = usePage<SharedProps>();
    const form = useForm({ email: '' });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/forgot-password');
    }
</script>

<svelte:head>
    <title>Forgot password</title>
</svelte:head>

<div class="flex min-h-screen items-center justify-center bg-zinc-950 px-4 text-zinc-100">
    <div class="w-full max-w-sm rounded-xl border border-zinc-800 bg-zinc-900 p-6 shadow-xl">
        <h1 class="text-xl font-semibold tracking-tight">Forgot password</h1>
        <p class="mt-1 text-sm text-zinc-400">
            Enter your email address and we will send you a password reset link.
        </p>

        {#if page.props.status}
            <div class="mt-4 rounded-lg border border-emerald-800/60 bg-emerald-950/60 px-3 py-2 text-xs text-emerald-300">
                {page.props.status}
            </div>
        {/if}

        <form onsubmit={submit} class="mt-6 space-y-4">
            <div>
                <label for="email" class="block text-sm font-medium text-zinc-300">Email</label>
                <input
                    id="email"
                    type="email"
                    bind:value={form.email}
                    class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                    required
                />
                {#if form.errors.email}
                    <p class="mt-1 text-xs text-red-400">{form.errors.email}</p>
                {/if}
            </div>

            <button
                type="submit"
                disabled={form.processing}
                class="w-full rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:opacity-50"
            >
                {form.processing ? 'Sending link...' : 'Email password reset link'}
            </button>
        </form>

        <p class="mt-4 text-center text-sm text-zinc-400">
            <Link href="/login" class="text-indigo-400 hover:text-indigo-300">Back to sign in</Link>
        </p>
    </div>
</div>
