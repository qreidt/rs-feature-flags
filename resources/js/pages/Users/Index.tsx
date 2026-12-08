import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Heading } from '@/components/catalyst/heading';
import { Select } from '@/components/catalyst/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import AppLayout from '@/layouts/app-layout';
import type { Role, User } from '@/types';

type ListedUser = User & { created_at: string };

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

const roles: Record<Role, string> = { viewer: 'Viewer', editor: 'Editor', admin: 'Admin' };

/** Saves on change. The value comes from the server, so a refused change snaps back. */
function RoleSelect({ user }: { user: ListedUser }) {
    const change = (role: string) => router.put(`/users/${user.id}`, { role }, { preserveScroll: true });

    return (
        <Select
            aria-label={`Role for ${user.name}`}
            className="min-w-32"
            value={user.role}
            onChange={(event) => change(event.target.value)}
        >
            {Object.entries(roles).map(([role, label]) => (
                <option key={role} value={role}>
                    {label}
                </option>
            ))}
        </Select>
    );
}

function RemoveUser({ user }: { user: ListedUser }) {
    const [open, setOpen] = useState(false);
    const [removing, setRemoving] = useState(false);

    const remove = () =>
        router.delete(`/users/${user.id}`, {
            preserveScroll: true,
            onStart: () => setRemoving(true),
            onFinish: () => {
                setRemoving(false);
                setOpen(false);
            },
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Remove
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Remove {user.name}?</DialogTitle>
                <DialogDescription>They lose access on their next request. This can't be undone.</DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={removing} onClick={remove}>
                        Remove
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

export default function Index({ users }: { users: ListedUser[] }) {
    const { auth, errors } = usePage().props;
    const error = errors.role ?? errors.user;

    return (
        <>
            <Head title="Users" />
            <Heading>Users</Heading>
            {error && (
                <p role="alert" className="mt-6 text-base/6 text-red-600 sm:text-sm/6 dark:text-red-500">
                    {error}
                </p>
            )}
            <Table className="mt-8">
                <TableHead>
                    <TableRow>
                        <TableHeader>Name</TableHeader>
                        <TableHeader>Email</TableHeader>
                        <TableHeader>Role</TableHeader>
                        <TableHeader>Added</TableHeader>
                        <TableHeader>
                            <span className="sr-only">Actions</span>
                        </TableHeader>
                    </TableRow>
                </TableHead>
                <TableBody>
                    {users.map((user) => {
                        const isYou = user.id === auth.user?.id;

                        return (
                            <TableRow key={user.id}>
                                <TableCell className="font-medium">
                                    <span className="flex items-center gap-2">
                                        {user.name}
                                        {isYou && <Badge>You</Badge>}
                                    </span>
                                </TableCell>
                                <TableCell className="text-zinc-500 dark:text-zinc-400">{user.email}</TableCell>
                                <TableCell>
                                    {isYou ? (
                                        <Badge color="indigo">{roles[user.role]}</Badge>
                                    ) : (
                                        <RoleSelect user={user} />
                                    )}
                                </TableCell>
                                <TableCell className="text-zinc-500 dark:text-zinc-400">
                                    {date.format(new Date(user.created_at))}
                                </TableCell>
                                <TableCell className="text-right">{!isYou && <RemoveUser user={user} />}</TableCell>
                            </TableRow>
                        );
                    })}
                </TableBody>
            </Table>
        </>
    );
}

Index.layout = AppLayout;
