<script lang="ts">
    import { Link } from '@inertiajs/svelte';
</script>

<svelte:head>
    <title>Reset link expired</title>
</svelte:head>

<div class="flex min-h-screen items-center justify-center bg-zinc-950 px-4 text-zinc-100">
    <div class="w-full max-w-sm rounded-xl border border-zinc-800 bg-zinc-900 p-6 shadow-xl">
        <h1 class="text-xl font-semibold tracking-tight">Reset link expired</h1>
        <p class="mt-2 text-sm text-zinc-400">
            This password reset link is invalid or has expired. Please request a new one.
        </p>

        <Link
            href="/forgot-password"
            class="mt-6 block w-full rounded-lg bg-indigo-600 px-4 py-2 text-center text-sm font-medium text-white transition hover:bg-indigo-500"
        >
            Request new reset link
        </Link>
    </div>
</div>
