import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { SharedProps } from '@/types/chat';

type ProfileProps = {
    emailVerified: boolean;
    hasApiToken: boolean;
    newApiToken: string | null;
};

export default function Profile({ emailVerified, hasApiToken, newApiToken }: ProfileProps) {
    const { auth, status } = usePage<SharedProps>().props;
    const user = auth.user;

    const profileForm = useForm({
        name: user?.name ?? '',
        email: user?.email ?? '',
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

    const submitProfile = (event: FormEvent) => {
        event.preventDefault();
        profileForm.patch('/settings/profile', { preserveScroll: true });
    };

    const submitPassword = (event: FormEvent) => {
        event.preventDefault();
        passwordForm.put('/settings/password', {
            preserveScroll: true,
            onSuccess: () => passwordForm.reset(),
        });
    };

    const submitLogoutOtherDevices = (event: FormEvent) => {
        event.preventDefault();
        otherDevicesForm.post('/settings/logout-other-devices', {
            preserveScroll: true,
            onSuccess: () => otherDevicesForm.reset(),
        });
    };

    const submitDeleteAccount = (event: FormEvent) => {
        event.preventDefault();
        deleteForm.delete('/settings/profile');
    };

    return (
        <>
            <Head title="Account settings" />
            <div className="min-h-screen bg-zinc-950 px-4 py-10 text-zinc-100">
                <div className="mx-auto max-w-2xl space-y-8">
                    <div className="flex items-center justify-between">
                        <div>
                            <h1 className="text-2xl font-semibold tracking-tight">Account settings</h1>
                            <p className="mt-1 text-sm text-zinc-400">
                                Manage your profile, password, sessions, and API token.
                            </p>
                        </div>
                        <Link
                            href="/rooms"
                            className="rounded-lg border border-zinc-700 px-3 py-1.5 text-sm text-zinc-200 hover:bg-zinc-800"
                        >
                            Back to chat
                        </Link>
                    </div>

                    {status && (
                        <div className="rounded-lg border border-emerald-800/60 bg-emerald-950/60 px-4 py-2.5 text-sm text-emerald-300">
                            {status}
                        </div>
                    )}

                    <section className="rounded-xl border border-zinc-800 bg-zinc-900 p-6">
                        <h2 className="text-base font-semibold">Profile information</h2>
                        <p className="mt-1 text-xs text-zinc-400">
                            Email status:{' '}
                            <span className={emailVerified ? 'text-emerald-400' : 'text-amber-400'}>
                                {emailVerified ? 'Verified' : 'Unverified'}
                            </span>
                        </p>

                        <form onSubmit={submitProfile} className="mt-4 space-y-4">
                            <div>
                                <label htmlFor="name" className="block text-sm font-medium text-zinc-300">
                                    Name
                                </label>
                                <input
                                    id="name"
                                    type="text"
                                    value={profileForm.data.name}
                                    onChange={(e) => profileForm.setData('name', e.target.value)}
                                    className="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                                    required
                                />
                                {profileForm.errors.name && (
                                    <p className="mt-1 text-xs text-red-400">{profileForm.errors.name}</p>
                                )}
                            </div>

                            <div>
                                <label htmlFor="email" className="block text-sm font-medium text-zinc-300">
                                    Email
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    value={profileForm.data.email}
                                    onChange={(e) => profileForm.setData('email', e.target.value)}
                                    className="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                                    required
                                />
                                {profileForm.errors.email && (
                                    <p className="mt-1 text-xs text-red-400">{profileForm.errors.email}</p>
                                )}
                            </div>

                            <button
                                type="submit"
                                disabled={profileForm.processing}
                                className="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500 disabled:opacity-50"
                            >
                                Save profile
                            </button>
                        </form>
                    </section>

                    <section className="rounded-xl border border-zinc-800 bg-zinc-900 p-6">
                        <h2 className="text-base font-semibold">Update password</h2>
                        <p className="mt-1 text-xs text-zinc-400">
                            Changing your password automatically signs out all other devices.
                        </p>

                        <form onSubmit={submitPassword} className="mt-4 space-y-4">
                            <div>
                                <label htmlFor="current_password" className="block text-sm font-medium text-zinc-300">
                                    Current password
                                </label>
                                <input
                                    id="current_password"
                                    type="password"
                                    value={passwordForm.data.current_password}
                                    onChange={(e) => passwordForm.setData('current_password', e.target.value)}
                                    className="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                                    required
                                />
                                {passwordForm.errors.current_password && (
                                    <p className="mt-1 text-xs text-red-400">{passwordForm.errors.current_password}</p>
                                )}
                            </div>

                            <div>
                                <label htmlFor="new_password" className="block text-sm font-medium text-zinc-300">
                                    New password
                                </label>
                                <input
                                    id="new_password"
                                    type="password"
                                    value={passwordForm.data.password}
                                    onChange={(e) => passwordForm.setData('password', e.target.value)}
                                    className="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                                    required
                                />
                                {passwordForm.errors.password && (
                                    <p className="mt-1 text-xs text-red-400">{passwordForm.errors.password}</p>
                                )}
                            </div>

                            <div>
                                <label
                                    htmlFor="password_confirmation"
                                    className="block text-sm font-medium text-zinc-300"
                                >
                                    Confirm new password
                                </label>
                                <input
                                    id="password_confirmation"
                                    type="password"
                                    value={passwordForm.data.password_confirmation}
                                    onChange={(e) => passwordForm.setData('password_confirmation', e.target.value)}
                                    className="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                                    required
                                />
                            </div>

                            <button
                                type="submit"
                                disabled={passwordForm.processing}
                                className="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500 disabled:opacity-50"
                            >
                                Update password
                            </button>
                        </form>
                    </section>

                    <section className="rounded-xl border border-zinc-800 bg-zinc-900 p-6">
                        <h2 className="text-base font-semibold">API token (Bearer auth)</h2>
                        <p className="mt-1 text-xs text-zinc-400">
                            Use a bearer token for stateless API requests to{' '}
                            <code className="text-zinc-300">/api/me</code> and{' '}
                            <code className="text-zinc-300">/api/rooms</code>.
                        </p>

                        {newApiToken && (
                            <div className="mt-3 rounded-lg border border-indigo-700/60 bg-indigo-950/60 p-3">
                                <p className="text-xs text-indigo-300">Copy your new API token:</p>
                                <code className="mt-1 block break-all text-xs font-mono text-white">{newApiToken}</code>
                            </div>
                        )}

                        <div className="mt-4 flex items-center gap-3">
                            <button
                                type="button"
                                onClick={() => router.post('/settings/api-token', {}, { preserveScroll: true })}
                                className="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500"
                            >
                                {hasApiToken ? 'Regenerate token' : 'Generate token'}
                            </button>
                            {hasApiToken && (
                                <button
                                    type="button"
                                    onClick={() => router.delete('/settings/api-token', { preserveScroll: true })}
                                    className="rounded-lg border border-zinc-700 px-4 py-2 text-sm text-zinc-300 hover:bg-zinc-800"
                                >
                                    Revoke token
                                </button>
                            )}
                        </div>
                    </section>

                    <section className="rounded-xl border border-zinc-800 bg-zinc-900 p-6">
                        <h2 className="text-base font-semibold">Log out other browser sessions</h2>
                        <p className="mt-1 text-xs text-zinc-400">
                            Confirm your password to sign out of all other devices while staying signed in here.
                        </p>

                        <form onSubmit={submitLogoutOtherDevices} className="mt-4 flex gap-3">
                            <input
                                type="password"
                                placeholder="Current password"
                                value={otherDevicesForm.data.password}
                                onChange={(e) => otherDevicesForm.setData('password', e.target.value)}
                                className="flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                                required
                            />
                            <button
                                type="submit"
                                disabled={otherDevicesForm.processing}
                                className="rounded-lg border border-zinc-700 px-4 py-2 text-sm font-medium text-zinc-200 hover:bg-zinc-800 disabled:opacity-50"
                            >
                                Log out other devices
                            </button>
                        </form>
                        {otherDevicesForm.errors.password && (
                            <p className="mt-1 text-xs text-red-400">{otherDevicesForm.errors.password}</p>
                        )}
                    </section>

                    <section className="rounded-xl border border-red-900/40 bg-zinc-900 p-6">
                        <h2 className="text-base font-semibold text-red-400">Delete account</h2>
                        <p className="mt-1 text-xs text-zinc-400">
                            Permanently delete your account and all of your messages.
                        </p>

                        <form onSubmit={submitDeleteAccount} className="mt-4 flex gap-3">
                            <input
                                type="password"
                                placeholder="Confirm password"
                                value={deleteForm.data.password}
                                onChange={(e) => deleteForm.setData('password', e.target.value)}
                                className="flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-red-500 focus:outline-none"
                                required
                            />
                            <button
                                type="submit"
                                disabled={deleteForm.processing}
                                className="rounded-lg bg-red-600 px-4 py-2 text-sm font-medium text-white hover:bg-red-500 disabled:opacity-50"
                            >
                                Delete account
                            </button>
                        </form>
                        {deleteForm.errors.password && (
                            <p className="mt-1 text-xs text-red-400">{deleteForm.errors.password}</p>
                        )}
                    </section>
                </div>
            </div>
        </>
    );
}
