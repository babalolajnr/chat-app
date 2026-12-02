import { Head, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { SharedProps } from '@/types/chat';

type VerifyEmailProps = {
    email: string;
};

export default function VerifyEmail({ email }: VerifyEmailProps) {
    const { status } = usePage<SharedProps>().props;
    const { post, processing } = useForm({});

    const resend = (event: FormEvent) => {
        event.preventDefault();
        post('/verify-email');
    };

    return (
        <>
            <Head title="Verify email" />
            <div className="flex min-h-screen items-center justify-center bg-zinc-950 px-4 text-zinc-100">
                <div className="w-full max-w-md rounded-xl border border-zinc-800 bg-zinc-900 p-6 shadow-xl">
                    <h1 className="text-xl font-semibold tracking-tight">Verify your email</h1>
                    <p className="mt-2 text-sm text-zinc-400">
                        Thanks for signing up! Before joining the chat rooms, please verify{' '}
                        <span className="font-medium text-zinc-200">{email}</span> by clicking the link we sent to your
                        inbox (check MailDev at <code className="text-zinc-300">http://localhost:1080</code> in local
                        dev).
                    </p>

                    {status && (
                        <div className="mt-4 rounded-lg border border-emerald-800/60 bg-emerald-950/60 px-3 py-2 text-xs text-emerald-300">
                            {status}
                        </div>
                    )}

                    <div className="mt-6 flex items-center justify-between gap-3">
                        <form onSubmit={resend}>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:opacity-50"
                            >
                                {processing ? 'Sending...' : 'Resend verification email'}
                            </button>
                        </form>

                        <button
                            type="button"
                            onClick={() => router.post('/logout')}
                            className="text-sm text-zinc-400 hover:text-zinc-200"
                        >
                            Sign out
                        </button>
                    </div>
                </div>
            </div>
        </>
    );
}
