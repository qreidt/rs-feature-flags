import { Bars3Icon, XMarkIcon } from '@heroicons/react/20/solid';
import * as Headless from '@headlessui/react';
import { type ReactNode, useState } from 'react';
import { NavbarItem } from '@/components/catalyst/navbar';

/** The kit's sidebar layout, with a top bar at every width instead of a navbar on phones only. */
export function AppFrame({
    sidebar,
    topBar,
    children,
}: {
    sidebar: ReactNode;
    topBar: ReactNode;
    children: ReactNode;
}) {
    const [open, setOpen] = useState(false);

    return (
        <div className="relative isolate flex min-h-svh w-full flex-col bg-white lg:pl-60 dark:bg-zinc-900">
            <div className="fixed inset-y-0 left-0 w-60 border-r border-zinc-950/10 bg-zinc-100 max-lg:hidden dark:border-white/10 dark:bg-zinc-950">
                {sidebar}
            </div>

            <Headless.Dialog open={open} onClose={setOpen} className="lg:hidden">
                <Headless.DialogBackdrop
                    transition
                    className="fixed inset-0 bg-black/30 transition data-closed:opacity-0 data-enter:duration-300 data-enter:ease-out data-leave:duration-200 data-leave:ease-in"
                />
                <Headless.DialogPanel
                    transition
                    className="fixed inset-y-0 w-full max-w-80 p-2 transition duration-300 ease-in-out data-closed:-translate-x-full"
                >
                    <div className="flex h-full flex-col rounded-lg bg-white shadow-xs ring-1 ring-zinc-950/5 dark:bg-zinc-900 dark:ring-white/10">
                        <div className="-mb-3 px-4 pt-3">
                            <Headless.CloseButton as={NavbarItem} aria-label="Close navigation">
                                <XMarkIcon />
                            </Headless.CloseButton>
                        </div>
                        {sidebar}
                    </div>
                </Headless.DialogPanel>
            </Headless.Dialog>

            <header className="flex min-h-14 items-center gap-2 border-b border-zinc-950/10 bg-zinc-100 px-4 lg:px-6 dark:border-white/10 dark:bg-zinc-950">
                <NavbarItem className="-ml-2 lg:hidden" onClick={() => setOpen(true)} aria-label="Open navigation">
                    <Bars3Icon />
                </NavbarItem>
                {topBar}
            </header>

            <main className="grow p-6 lg:p-10">
                <div className="mx-auto max-w-6xl">{children}</div>
            </main>
        </div>
    );
}
