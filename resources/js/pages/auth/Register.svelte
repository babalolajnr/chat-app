<script lang="ts">
    import { Link, useForm } from '@inertiajs/svelte';

    const form = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        form.post('/register');
    }
</script>

<svelte:head>
    <title>Register</title>
</svelte:head>

<div class="flex min-h-screen items-center justify-center bg-zinc-950 px-4 text-zinc-100">
    <div class="w-full max-w-sm rounded-xl border border-zinc-800 bg-zinc-900 p-6 shadow-xl">
        <h1 class="text-xl font-semibold tracking-tight">Create an account</h1>
        <p class="mt-1 text-sm text-zinc-400">Join the conversation in real time.</p>

        <form onsubmit={submit} class="mt-6 space-y-4">
            <div>
                <label for="name" class="block text-sm font-medium text-zinc-300">Name</label>
                <input
                    id="name"
                    type="text"
                    bind:value={form.name}
                    class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                    required
                />
                {#if form.errors.name}
                    <p class="mt-1 text-xs text-red-400">{form.errors.name}</p>
                {/if}
            </div>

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
                <label for="password" class="block text-sm font-medium text-zinc-300">Password</label>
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
                    Confirm password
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
                {form.processing ? 'Creating account...' : 'Register'}
            </button>
        </form>

        <p class="mt-4 text-center text-sm text-zinc-400">
            Already have an account?
            <Link href="/login" class="text-indigo-400 hover:text-indigo-300">Sign in</Link>
        </p>
    </div>
</div>
