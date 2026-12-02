<script lang="ts">
    import { useForm } from '@inertiajs/svelte';

    type Props = {
        token: string;
        email: string;
    };

    let { token, email }: Props = $props();

    const form = useForm({
        token: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    $effect(() => {
        form.token = token;
        form.email = email;
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/reset-password');
    }
</script>

<svelte:head>
    <title>Reset password</title>
</svelte:head>

<div class="flex min-h-screen items-center justify-center bg-zinc-950 px-4 text-zinc-100">
    <div class="w-full max-w-sm rounded-xl border border-zinc-800 bg-zinc-900 p-6 shadow-xl">
        <h1 class="text-xl font-semibold tracking-tight">Reset password</h1>
        <p class="mt-1 text-sm text-zinc-400">Choose a new password for your account.</p>

        <form onsubmit={submit} class="mt-6 space-y-4">
            <div>
                <label for="email" class="block text-sm font-medium text-zinc-300">Email</label>
                <input
                    id="email"
                    type="email"
                    value={form.email}
                    readonly
                    autocomplete="username"
                    class="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-950/60 px-3 py-2 text-sm text-zinc-400"
                />
                {#if form.errors.email}
                    <p class="mt-1 text-xs text-red-400">{form.errors.email}</p>
                {/if}
            </div>

            <div>
                <label for="password" class="block text-sm font-medium text-zinc-300">New password</label>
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

            <div>
                <label for="password_confirmation" class="block text-sm font-medium text-zinc-300">
                    Confirm new password
                </label>
                <input
                    id="password_confirmation"
                    type="password"
                    bind:value={form.password_confirmation}
                    class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                    required
                />
            </div>

            <button
                type="submit"
                disabled={form.processing}
                class="w-full rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:opacity-50"
            >
                {form.processing ? 'Resetting...' : 'Reset password'}
            </button>
        </form>
    </div>
</div>
