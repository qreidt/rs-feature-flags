import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Select } from '@/components/catalyst/select';
import type { Project } from '@/types';

/** A `project_id` select. The first option sends an empty value, saved as none. */
export function ProjectSelect({
    projects,
    start,
    error,
    none = 'No project',
    hint = 'Group it with related flags. You can change it later.',
}: {
    projects: Project[];
    start?: number | null;
    error?: string;
    /** The first option's label: a flag in no project, or a connection reading every flag. */
    none?: string;
    hint?: string;
}) {
    return (
        <Field>
            <Label>Project</Label>
            <Description>{hint}</Description>
            <Select name="project_id" defaultValue={start ?? ''} invalid={Boolean(error)}>
                <option value="">{none}</option>
                {projects.map((project) => (
                    <option key={project.id} value={project.id}>
                        {project.name}
                    </option>
                ))}
            </Select>
            {error && <ErrorMessage>{error}</ErrorMessage>}
        </Field>
    );
}
