import { ChevronLeftIcon } from '@heroicons/react/16/solid';
import { Head } from '@inertiajs/react';
import { DescriptionDetails, DescriptionList, DescriptionTerm } from '@/components/catalyst/description-list';
import { Heading } from '@/components/catalyst/heading';
import { Link } from '@/components/catalyst/link';
import { FlagTypeBadge } from '@/components/flag-type-badge';
import AppLayout from '@/layouts/app-layout';
import type { Flag } from '@/types';

const dateTime = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });

function DefaultValue({ flag }: { flag: Flag }) {
    if (flag.value_type === 'json') {
        return <pre className="overflow-x-auto font-mono text-sm/6">{JSON.stringify(flag.default_value, null, 2)}</pre>;
    }

    return <span className="font-mono">{JSON.stringify(flag.default_value)}</span>;
}

export default function Show({ flag }: { flag: Flag }) {
    return (
        <>
            <Head title={flag.key} />
            <Link href="/flags" className="inline-flex items-center gap-2 text-sm/6 text-zinc-500 dark:text-zinc-400">
                <ChevronLeftIcon className="size-4 fill-zinc-400 dark:fill-zinc-500" />
                Flags
            </Link>
            <div className="mt-4 flex flex-wrap items-center gap-x-4 gap-y-2">
                <Heading className="font-mono">{flag.key}</Heading>
                <FlagTypeBadge type={flag.value_type} />
            </div>
            <DescriptionList className="mt-10">
                <DescriptionTerm>Description</DescriptionTerm>
                <DescriptionDetails>
                    {flag.description ?? <span className="text-zinc-500 dark:text-zinc-400">No description</span>}
                </DescriptionDetails>
                <DescriptionTerm>Type</DescriptionTerm>
                <DescriptionDetails>{flag.value_type}</DescriptionDetails>
                <DescriptionTerm>Default value</DescriptionTerm>
                <DescriptionDetails>
                    <DefaultValue flag={flag} />
                </DescriptionDetails>
                <DescriptionTerm>Created</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(flag.created_at))}</DescriptionDetails>
                <DescriptionTerm>Updated</DescriptionTerm>
                <DescriptionDetails>{dateTime.format(new Date(flag.updated_at))}</DescriptionDetails>
            </DescriptionList>
        </>
    );
}

Show.layout = AppLayout;
