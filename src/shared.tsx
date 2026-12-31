import { Group, Modal, ScrollArea, Text } from "@mantine/core";
import type { ReactNode } from "react";

export function SettingRow({ label, description, id, children }: {
  label: ReactNode; description?: ReactNode; id?: string; children: ReactNode;
}) {
  return <div className="setting-row">
    <div>
      <Text component="div" size="sm" id={id && id + "-label"}>{label}</Text>
      {description && <Text component="div" size="xs" c="dimmed">{description}</Text>}
    </div>
    <Group className="row-control" gap={8} justify="flex-end">{children}</Group>
  </div>;
}

export function ActionModal({ opened, onClose, title, closeLabel, busy, children, footer }: {
  opened: boolean; onClose: () => void; title: string; closeLabel: string; busy: boolean;
  children: ReactNode; footer: ReactNode;
}) {
  return <Modal opened={opened} onClose={onClose} title={title} size={560} padding={0}
    classNames={{ content: "task-dialog-content", body: "task-dialog-body" }}
    closeButtonProps={{ "aria-label": closeLabel, disabled: busy }}
    closeOnEscape={!busy} closeOnClickOutside={!busy}>
    <ScrollArea.Autosize className="task-dialog-scroll" scrollbars="y" type="auto" scrollbarSize={8}
      viewportProps={{ tabIndex: 0, role: "region", "aria-label": title }}>
      <div className="task-dialog-padding" tabIndex={-1} data-autofocus={busy || undefined}>{children}</div>
    </ScrollArea.Autosize>
    <div className="task-footer">{footer}</div>
  </Modal>;
}

export const FolderIcon = <svg aria-hidden="true" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinejoin="round"><path d="M2 7a2 2 0 0 1 2-2h5l2 2h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2zM2 10h20"/></svg>;

export const GithubIcon = <svg aria-hidden="true" viewBox="0 0 24 24" width="18" height="18" fill="currentColor"><path d="M12 .8a11.2 11.2 0 0 0-3.54 21.83c.56.1.77-.24.77-.54v-2.1c-3.13.68-3.79-1.33-3.79-1.33-.51-1.3-1.25-1.65-1.25-1.65-1.02-.7.08-.69.08-.69 1.13.08 1.72 1.16 1.72 1.16 1 1.72 2.63 1.22 3.27.93.1-.73.39-1.22.71-1.5-2.5-.28-5.13-1.25-5.13-5.57 0-1.23.44-2.23 1.16-3.02-.12-.28-.5-1.43.11-2.98 0 0 .95-.3 3.08 1.15A10.7 10.7 0 0 1 12 6.1c.95 0 1.9.13 2.8.38 2.14-1.45 3.08-1.15 3.08-1.15.62 1.55.23 2.7.12 2.98.72.79 1.15 1.79 1.15 3.02 0 4.33-2.63 5.29-5.14 5.57.4.35.76 1.03.76 2.08v3.1c0 .3.2.65.78.54A11.2 11.2 0 0 0 12 .8Z"/></svg>;

export const BackIcon = <svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.5"><path d="M20 12H4m7-7-7 7 7 7" strokeLinecap="round" strokeLinejoin="round"/></svg>;

export const SettingsIcon = <svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinejoin="round"><path d="M10 2h4l.6 2.6a8 8 0 0 1 2.5 1.5l2.6-.8 2 3.4-2 1.9a8 8 0 0 1 0 2.8l2 1.9-2 3.4-2.6-.8a8 8 0 0 1-2.5 1.5L14 22h-4l-.6-2.6a8 8 0 0 1-2.5-1.5l-2.6.8-2-3.4 2-1.9a8 8 0 0 1 0-2.8l-2-1.9 2-3.4 2.6.8a8 8 0 0 1 2.5-1.5z"/><circle cx="12" cy="12" r="3.3"/></svg>;
