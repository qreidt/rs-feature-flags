import { PlusIcon } from '@heroicons/react/16/solid';
import { Head, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Badge } from '@/components/catalyst/badge';
import { Button } from '@/components/catalyst/button';
import { Dialog, DialogActions, DialogDescription, DialogTitle } from '@/components/catalyst/dialog';
import { Subheading } from '@/components/catalyst/heading';
import { Select } from '@/components/catalyst/select';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/catalyst/table';
import { Text } from '@/components/catalyst/text';
import { TableCard } from '@/components/card';
import { CopyButton } from '@/components/copy-button';
import { PageHeader } from '@/components/page-header';
import AppLayout from '@/layouts/app-layout';
import type { Invitation, IssuedInvitation, Role, User } from '@/types';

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

function IssuedInvitationCallout({ issued }: { issued: IssuedInvitation }) {
    return (
        <div className="mt-8 rounded-lg bg-green-50 p-4 ring-1 ring-green-600/20 dark:bg-green-500/10 dark:ring-green-500/25">
            <Subheading>Invitation for {issued.email}</Subheading>
            <Text className="mt-1">
                Send this link yourself. You won't see it again. It expires on{' '}
                {date.format(new Date(issued.expires_at))}.
            </Text>
            <div className="mt-3 flex flex-wrap items-center gap-2">
                <code className="min-w-0 rounded-md bg-white px-2 py-1 font-mono text-sm break-all text-zinc-950 ring-1 ring-zinc-950/10 dark:bg-zinc-900 dark:text-white dark:ring-white/10">
                    {issued.link}
                </code>
                <CopyButton text={issued.link} />
            </div>
        </div>
    );
}

function RevokeInvitation({ invitation }: { invitation: Invitation }) {
    const [open, setOpen] = useState(false);
    const [revoking, setRevoking] = useState(false);

    const revoke = () =>
        router.delete(`/invitations/${invitation.id}`, {
            preserveScroll: true,
            onStart: () => setRevoking(true),
            onFinish: () => {
                setRevoking(false);
                setOpen(false);
            },
        });

    return (
        <>
            <Button outline onClick={() => setOpen(true)}>
                Revoke
            </Button>
            <Dialog open={open} onClose={setOpen}>
                <DialogTitle>Revoke the invitation for {invitation.email}?</DialogTitle>
                <DialogDescription>The link stops working. This can't be undone.</DialogDescription>
                <DialogActions>
                    <Button plain onClick={() => setOpen(false)}>
                        Cancel
                    </Button>
                    <Button color="red" disabled={revoking} onClick={revoke}>
                        Revoke
                    </Button>
                </DialogActions>
            </Dialog>
        </>
    );
}

function PendingInvitations({ invitations }: { invitations: Invitation[] }) {
    return (
        <section className="mt-12">
            <Subheading>Pending invitations</Subheading>
            <TableCard className="mt-4">
                <TableHead>
                    <TableRow>
                        <TableHeader>Email</TableHeader>
                        <TableHeader>Role</TableHeader>
                        <TableHeader>Invited by</TableHeader>
                        <TableHeader>Expires</TableHeader>
                        <TableHeader>
                            <span className="sr-only">Actions</span>
                        </TableHeader>
                    </TableRow>
                </TableHead>
                <TableBody>
                    {invitations.map((invitation) => (
                        <TableRow key={invitation.id}>
                            <TableCell className="font-medium">{invitation.email}</TableCell>
                            <TableCell>{roles[invitation.role]}</TableCell>
                            <TableCell className="text-zinc-500 dark:text-zinc-400">
                                {invitation.inviter?.name ?? 'Someone removed'}
                            </TableCell>
                            <TableCell className="text-zinc-500 dark:text-zinc-400">
                                {date.format(new Date(invitation.expires_at))}
                            </TableCell>
                            <TableCell className="text-right">
                                <RevokeInvitation invitation={invitation} />
                            </TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </TableCard>
        </section>
    );
}

export default function Index({ users, invitations }: { users: ListedUser[]; invitations: Invitation[] }) {
    const { auth, errors } = usePage().props;
    const { issued_invitation } = usePage().flash;
    const error = errors.role ?? errors.user;

    return (
        <>
            <Head title="Users" />
            <PageHeader
                title="Users"
                description="Who can sign in, and what each of them can change."
                action={
                    <Button href="/invitations/create">
                        <PlusIcon />
                        Invite user
                    </Button>
                }
            />
            {issued_invitation && <IssuedInvitationCallout issued={issued_invitation} />}
            {error && (
                <p role="alert" className="mt-6 text-base/6 text-red-600 sm:text-sm/6 dark:text-red-500">
                    {error}
                </p>
            )}
            <TableCard className="mt-8">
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
            </TableCard>
            {invitations.length > 0 && <PendingInvitations invitations={invitations} />}
        </>
    );
}

Index.layout = AppLayout;
