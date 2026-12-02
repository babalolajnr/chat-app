import { Head, Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { SharedProps } from '@/types/chat';

export default function ForgotPassword() {
    const { status } = usePage<SharedProps>().props;
    const { data, setData, post, processing, errors } = useForm({
        email: '',
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        post('/forgot-password');
    };

    return (
        <>
            <Head title="Forgot password" />
            <div className="flex min-h-screen items-center justify-center bg-zinc-950 px-4 text-zinc-100">
                <div className="w-full max-w-sm rounded-xl border border-zinc-800 bg-zinc-900 p-6 shadow-xl">
                    <h1 className="text-xl font-semibold tracking-tight">Forgot password</h1>
                    <p className="mt-1 text-sm text-zinc-400">
                        Enter your email address and we will send you a password reset link.
                    </p>

                    {status && (
                        <div className="mt-4 rounded-lg border border-emerald-800/60 bg-emerald-950/60 px-3 py-2 text-xs text-emerald-300">
                            {status}
                        </div>
                    )}

                    <form onSubmit={submit} className="mt-6 space-y-4">
                        <div>
                            <label htmlFor="email" className="block text-sm font-medium text-zinc-300">
                                Email
                            </label>
                            <input
                                id="email"
                                type="email"
                                value={data.email}
                                onChange={(e) => setData('email', e.target.value)}
                                className="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100 focus:border-indigo-500 focus:outline-none"
                                required
                                autoFocus
                            />
                            {errors.email && <p className="mt-1 text-xs text-red-400">{errors.email}</p>}
                        </div>

                        <button
                            type="submit"
                            disabled={processing}
                            className="w-full rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:opacity-50"
                        >
                            {processing ? 'Sending link...' : 'Email password reset link'}
                        </button>
                    </form>

                    <p className="mt-4 text-center text-sm text-zinc-400">
                        <Link href="/login" className="text-indigo-400 hover:text-indigo-300">
                            Back to sign in
                        </Link>
                    </p>
                </div>
            </div>
        </>
    );
}
