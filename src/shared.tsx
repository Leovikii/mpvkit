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
