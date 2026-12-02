<script lang="ts">
    import { Link, useForm, usePage } from '@inertiajs/svelte';
    import type { SharedProps } from '@/types/chat';

    const page = usePage<SharedProps>();
    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/login');
    }
</script>

<svelte:head>
    <title>Sign in</title>
</svelte:head>

<div class="flex min-h-screen items-center justify-center bg-zinc-950 px-4 text-zinc-100">
    <div class="w-full max-w-sm rounded-xl border border-zinc-800 bg-zinc-900 p-6 shadow-xl">
        <h1 class="text-xl font-semibold tracking-tight">Sign in</h1>
        <p class="mt-1 text-sm text-zinc-400">Sign in to join the chat rooms.</p>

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

            <div>
                <div class="flex items-center justify-between">
                    <label for="password" class="block text-sm font-medium text-zinc-300">Password</label>
                    <Link href="/forgot-password" class="text-xs text-indigo-400 hover:text-indigo-300">
                        Forgot password?
                    </Link>
                </div>
                <input
                    id="password"
                    type="password"
                    bind:value={form.password}
                    class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                    required
                />
                {#if form.errors.password}
                    <p class="mt-1 text-xs text-red-400">{form.errors.password}</p>
                {/if}
            </div>

            <label class="flex items-center gap-2 text-sm text-zinc-300">
                <input
                    type="checkbox"
                    bind:checked={form.remember}
                    class="rounded border-zinc-700 bg-zinc-950 text-indigo-500"
                />
                Remember me
            </label>

            <button
                type="submit"
                disabled={form.processing}
                class="w-full rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:opacity-50"
            >
                {form.processing ? 'Signing in...' : 'Sign in'}
            </button>
        </form>

        <p class="mt-4 text-center text-sm text-zinc-400">
            Need an account?
            <Link href="/register" class="text-indigo-400 hover:text-indigo-300">Register</Link>
        </p>
    </div>
</div>
