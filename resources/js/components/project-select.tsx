import { Description, ErrorMessage, Field, Label } from '@/components/catalyst/fieldset';
import { Select } from '@/components/catalyst/select';
import type { Project } from '@/types';

/** A flag's project on its create and edit forms. "No project" sends an empty value, saved as none. */
export function ProjectSelect({
    projects,
    start,
    error,
}: {
    projects: Project[];
    start?: number | null;
    error?: string;
}) {
    return (
        <Field>
            <Label>Project</Label>
            <Description>Group it with related flags. You can change it later.</Description>
            <Select name="project_id" defaultValue={start ?? ''} invalid={Boolean(error)}>
                <option value="">No project</option>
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
