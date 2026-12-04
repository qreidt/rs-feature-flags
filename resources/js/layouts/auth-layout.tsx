import type { ReactNode } from 'react';
import { AuthLayout as CatalystAuthLayout } from '@/components/catalyst/auth-layout';

export default function AuthLayout({ children }: { children: ReactNode }) {
    return <CatalystAuthLayout>{children}</CatalystAuthLayout>;
}
