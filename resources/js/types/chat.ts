export type User = {
    id: number;
    name: string;
    email: string;
};

export type Room = {
    id: number;
    owner_id: number;
    name: string;
    slug: string;
    description: string | null;
    is_private: boolean;
    messages_count?: number;
};

export type Message = {
    id: number;
    room_id: number;
    user_id: number;
    body: string;
    created_at: string;
    user?: User;
    user_name?: string;
};

export type SharedProps = {
    name: string;
    status: string | null;
    auth: {
        user: User | null;
    };
};
