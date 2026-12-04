import * as Headless from '@headlessui/react';
import { Link as InertiaLink, type InertiaLinkProps } from '@inertiajs/react';
import React, { forwardRef, useEffect } from 'react';

import { isAppHref } from '../../lib/app-href';

// Catalyst links are for app URLs only: Inertia would try to visit anything else as a page.
// The check exists in development builds only, so production carries neither the hook nor the import.
const useAppHrefWarning: (url: string | undefined, isDownload: boolean) => void = import.meta.env.DEV
    ? (url, isDownload) => {
          useEffect(() => {
              if (isDownload || (url !== undefined && !isAppHref(url, window.location.origin))) {
                  console.warn(
                      `Catalyst Link: "${url ?? ''}" is not an app URL. Use a plain <a> for external, mailto:, tel: and download links.`,
                  );
              }
          }, [url, isDownload]);
      }
    : () => {};

export const Link = forwardRef(function Link(props: InertiaLinkProps, ref: React.ForwardedRef<HTMLAnchorElement>) {
    useAppHrefWarning(
        typeof props.href === 'string' ? props.href : props.href?.url,
        props.download !== undefined && props.download !== null && props.download !== false,
    );

    return (
        <Headless.DataInteractive>
            <InertiaLink {...props} ref={ref} />
        </Headless.DataInteractive>
    );
});
