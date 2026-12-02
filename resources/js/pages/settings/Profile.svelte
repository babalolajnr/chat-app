<script lang="ts">
    import { Link, router, useForm, usePage } from '@inertiajs/svelte';
    import type { SharedProps } from '@/types/chat';

    type Props = {
        emailVerified: boolean;
        hasApiToken: boolean;
        newApiToken: string | null;
    };

    let { emailVerified, hasApiToken, newApiToken }: Props = $props();

    const page = usePage<SharedProps>();

    const profileForm = useForm({
        name: page.props.auth.user?.name ?? '',
        email: page.props.auth.user?.email ?? '',
    });

    const passwordForm = useForm({
        current_password: '',
        password: '',
        password_confirmation: '',
    });

    const otherDevicesForm = useForm({
        password: '',
    });

    const deleteForm = useForm({
        password: '',
    });

    function submitProfile(event: SubmitEvent) {
        event.preventDefault();
        profileForm.patch('/settings/profile', { preserveScroll: true });
    }

    function submitPassword(event: SubmitEvent) {
        event.preventDefault();
        passwordForm.put('/settings/password', {
            preserveScroll: true,
            onSuccess: () => passwordForm.reset(),
        });
    }

    function submitLogoutOtherDevices(event: SubmitEvent) {
        event.preventDefault();
        otherDevicesForm.post('/settings/logout-other-devices', {
            preserveScroll: true,
            onSuccess: () => otherDevicesForm.reset(),
        });
    }

    function submitDeleteAccount(event: SubmitEvent) {
        event.preventDefault();
        deleteForm.delete('/settings/profile');
    }
</script>

<svelte:head>
    <title>Account settings</title>
</svelte:head>

<div class="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
    <div class="mx-auto max-w-2xl space-y-8">
        <div class="flex items-center justify-between">
            <div>
                <h1 class="text-2xl font-semibold tracking-tight">Account settings</h1>
                <p class="mt-1 text-sm text-zinc-400">
                    Manage your profile, password, sessions, and API token.
                </p>
            </div>
            <Link
                href="/rooms"
                class="rounded-lg border border-zinc-700 px-3 py-1.5 text-sm text-zinc-200 hover:bg-zinc-800"
            >
                Back to chat
            </Link>
        </div>

        {#if page.props.status}
            <div class="rounded-lg border border-emerald-800/60 bg-emerald-950/60 px-4 py-2.5 text-sm text-emerald-300">
                {page.props.status}
            </div>
        {/if}

        <section class="rounded-xl border border-zinc-800 bg-zinc-900 p-6">
            <h2 class="text-base font-semibold">Profile information</h2>
            <p class="mt-1 text-xs text-zinc-400">
                Email status:
                <span class={emailVerified ? 'text-emerald-400' : 'text-amber-400'}>
                    {emailVerified ? 'Verified' : 'Unverified'}
                </span>
            </p>

            <form onsubmit={submitProfile} class="mt-4 space-y-4">
                <div>
                    <label for="name" class="block text-sm font-medium text-zinc-300">Name</label>
                    <input
                        id="name"
                        type="text"
                        bind:value={profileForm.name}
                        class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                        required
                    />
                    {#if profileForm.errors.name}
                        <p class="mt-1 text-xs text-red-400">{profileForm.errors.name}</p>
                    {/if}
                </div>

                <div>
                    <label for="email" class="block text-sm font-medium text-zinc-300">Email</label>
                    <input
                        id="email"
                        type="email"
                        bind:value={profileForm.email}
                        class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                        required
                    />
                    {#if profileForm.errors.email}
                        <p class="mt-1 text-xs text-red-400">{profileForm.errors.email}</p>
                    {/if}
                </div>

                <button
                    type="submit"
                    disabled={profileForm.processing}
                    class="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500 disabled:opacity-50"
                >
                    Save profile
                </button>
            </form>
        </section>

        <section class="rounded-xl border border-zinc-800 bg-zinc-900 p-6">
            <h2 class="text-base font-semibold">Update password</h2>
            <p class="mt-1 text-xs text-zinc-400">
                Changing your password automatically signs out all other devices.
            </p>

            <form onsubmit={submitPassword} class="mt-4 space-y-4">
                <div>
                    <label for="current_password" class="block text-sm font-medium text-zinc-300">
                        Current password
                    </label>
                    <input
                        id="current_password"
                        type="password"
                        bind:value={passwordForm.current_password}
                        class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                        required
                    />
                    {#if passwordForm.errors.current_password}
                        <p class="mt-1 text-xs text-red-400">{passwordForm.errors.current_password}</p>
                    {/if}
                </div>

                <div>
                    <label for="new_password" class="block text-sm font-medium text-zinc-300">
                        New password
                    </label>
                    <input
                        id="new_password"
                        type="password"
                        bind:value={passwordForm.password}
                        class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                        required
                    />
                    {#if passwordForm.errors.password}
                        <p class="mt-1 text-xs text-red-400">{passwordForm.errors.password}</p>
                    {/if}
                </div>

                <div>
                    <label for="password_confirmation" class="block text-sm font-medium text-zinc-300">
                        Confirm new password
                    </label>
                    <input
                        id="password_confirmation"
                        type="password"
                        bind:value={passwordForm.password_confirmation}
                        class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                        required
                    />
                </div>

                <button
                    type="submit"
                    disabled={passwordForm.processing}
                    class="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500 disabled:opacity-50"
                >
                    Update password
                </button>
            </form>
        </section>

        <section class="rounded-xl border border-zinc-800 bg-zinc-900 p-6">
            <h2 class="text-base font-semibold">API token (Bearer auth)</h2>
            <p class="mt-1 text-xs text-zinc-400">
                Use a bearer token for stateless API requests to
                <code class="text-zinc-300">/api/me</code> and
                <code class="text-zinc-300">/api/rooms</code>.
            </p>

            {#if newApiToken}
                <div class="mt-3 rounded-lg border border-indigo-700/60 bg-indigo-950/60 p-3">
                    <p class="text-xs text-indigo-300">Copy your new API token:</p>
                    <code class="mt-1 block break-all text-xs font-mono text-white">
                        {newApiToken}
                    </code>
                </div>
            {/if}

            <div class="mt-4 flex items-center gap-3">
                <button
                    type="button"
                    onclick={() => router.post('/settings/api-token', {}, { preserveScroll: true })}
                    class="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500"
                >
                    {hasApiToken ? 'Regenerate token' : 'Generate token'}
                </button>
                {#if hasApiToken}
                    <button
                        type="button"
                        onclick={() => router.delete('/settings/api-token', { preserveScroll: true })}
                        class="rounded-lg border border-zinc-700 px-4 py-2 text-sm text-zinc-300 hover:bg-zinc-800"
                    >
                        Revoke token
                    </button>
                {/if}
            </div>
        </section>

        <section class="rounded-xl border border-zinc-800 bg-zinc-900 p-6">
            <h2 class="text-base font-semibold">Log out other browser sessions</h2>
            <p class="mt-1 text-xs text-zinc-400">
                Confirm your password to sign out of all other devices while staying signed in here.
            </p>

            <form onsubmit={submitLogoutOtherDevices} class="mt-4 flex gap-3">
                <input
                    type="password"
                    placeholder="Current password"
                    bind:value={otherDevicesForm.password}
                    class="flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                    required
                />
                <button
                    type="submit"
                    disabled={otherDevicesForm.processing}
                    class="rounded-lg border border-zinc-700 px-4 py-2 text-sm font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-50"
                >
                    Log out other devices
                </button>
            </form>
            {#if otherDevicesForm.errors.password}
                <p class="mt-1 text-xs text-red-400">{otherDevicesForm.errors.password}</p>
            {/if}
        </section>

        <section class="rounded-xl border border-red-900/40 bg-zinc-900 p-6">
            <h2 class="text-base font-semibold text-red-400">Delete account</h2>
            <p class="mt-1 text-xs text-zinc-400">
                Permanently delete your account and all of your messages.
            </p>

            <form onsubmit={submitDeleteAccount} class="mt-4 flex gap-3">
                <input
                    type="password"
                    placeholder="Confirm password"
                    bind:value={deleteForm.password}
                    class="flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-red-500 focus:outline-none"
                    required
                />
                <button
                    type="submit"
                    disabled={deleteForm.processing}
                    class="rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white hover:bg-red-500 disabled:opacity-50"
                >
                    Delete account
                </button>
            </form>
            {#if deleteForm.errors.password}
                <p class="mt-1 text-xs text-red-400">{deleteForm.errors.password}</p>
            {/if}
        </section>
    </div>
</div>
