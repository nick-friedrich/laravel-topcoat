import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';

interface User {
    id: number;
    name: string;
}

interface Chirp {
    id: number;
    text: string;
    user: User;
}

interface Props {
    user: User | null;
    chirps: Chirp[];
}

export default function Chirps({ user, chirps }: Props) {
    const [text, setText] = useState('');

    return (
        <>
            <Head title="Chirper: Laravel Rust + Inertia + React" />
            <main>
                <h1>Chirper</h1>
                <p className="sub">Laravel Rust backend, Inertia + React frontend.</p>
                <section className="composer">
                    {user ? (
                        <>
                            <Form action="/logout" method="post" className="row">
                                <span className="who">
                                    Logged in as <b>{user.name}</b>
                                </span>
                                <button type="submit" className="ghost">
                                    Log out
                                </button>
                            </Form>
                            <Form action="/chirps" method="post" onSuccess={() => setText('')}>
                                {({ errors }) => (
                                    <>
                                        <textarea
                                            name="text"
                                            placeholder="What's happening?"
                                            value={text}
                                            onChange={(e) => setText(e.target.value)}
                                        />
                                        <div className="row">
                                            <span className="count">{text.length} / 280</span>
                                            <span className="error">{errors.text}</span>
                                            <button type="submit">Chirp</button>
                                        </div>
                                    </>
                                )}
                            </Form>
                        </>
                    ) : (
                        <Form action="/login" method="post">
                            {({ errors }) => (
                                <>
                                    <input type="email" name="email" defaultValue="ferris@example.com" />
                                    <input type="password" name="password" placeholder="Password" />
                                    <div className="row">
                                        <span className="error">{errors.email ?? errors.password}</span>
                                        <button type="submit">Log in</button>
                                    </div>
                                </>
                            )}
                        </Form>
                    )}
                </section>
                <ul className="feed">
                    {chirps.map((chirp) => (
                        <li key={chirp.id}>
                            <b>{chirp.user.name}</b>
                            <p>{chirp.text}</p>
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}
