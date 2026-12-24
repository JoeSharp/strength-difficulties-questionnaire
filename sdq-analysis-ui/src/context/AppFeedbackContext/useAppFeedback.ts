import React from "react";

export type NotificationType = "danger" | "success" | "warning";

export type AppFeedbackItem =
  | {
      kind: "job";
      id: number;
      message: string;
      startedAt: number;
      completedAt?: number;
    }
  | {
      kind: "notification";
      id: number;
      status: number;
      message: string;
      type: NotificationType;
    };

export interface IAppFeedbackState {
  items: AppFeedbackItem[];
  beginJob: (message: string) => number;
  endJob: (id: number) => void;
  addNotification: (
    type: NotificationType,
    status: number,
    message: string,
  ) => void;
  dismissNotification: (id: number) => void;
}

const MINIMUM_JOB_DISPLAY_MS = 2000;
const COMPLETED_JOB_DISPLAY_MS = 2000;
let nextId = 0;

function useAppFeedback(): IAppFeedbackState {
  const [items, setItems] = React.useState<AppFeedbackItem[]>([]);
  const itemsRef = React.useRef<AppFeedbackItem[]>([]);
  const removalTimers = React.useRef(
    new Map<number, ReturnType<typeof setTimeout>>(),
  );

  const updateItems = React.useCallback(
    (update: (current: AppFeedbackItem[]) => AppFeedbackItem[]) => {
      const next = update(itemsRef.current);
      itemsRef.current = next;
      setItems(next);
    },
    [],
  );

  const beginJob = React.useCallback(
    (message: string) => {
      const id = nextId++;
      const job: AppFeedbackItem = {
        kind: "job",
        id,
        message,
        startedAt: Date.now(),
      };
      updateItems((current) => [...current, job]);
      return id;
    },
    [updateItems],
  );

  const endJob = React.useCallback(
    (id: number) => {
      if (removalTimers.current.has(id)) {
        return;
      }

      const job = itemsRef.current.find(
        (item) => item.kind === "job" && item.id === id,
      );
      if (!job || job.kind !== "job") {
        return;
      }

      const completedAt = Date.now();
      updateItems((current) =>
        current.map((item) =>
          item.kind === "job" && item.id === id
            ? { ...item, completedAt }
            : item,
        ),
      );

      const removeJob = () => {
        removalTimers.current.delete(id);
        updateItems((current) =>
          current.filter((item) => item.kind !== "job" || item.id !== id),
        );
      };

      const remainingTime = Math.max(
        MINIMUM_JOB_DISPLAY_MS - (completedAt - job.startedAt),
        COMPLETED_JOB_DISPLAY_MS,
      );

      removalTimers.current.set(id, setTimeout(removeJob, remainingTime));
    },
    [updateItems],
  );

  const addNotification = React.useCallback(
    (type: NotificationType, status: number, message: string) => {
      const notification: AppFeedbackItem = {
        kind: "notification",
        id: nextId++,
        type,
        status,
        message,
      };
      updateItems((current) => [...current, notification]);
    },
    [updateItems],
  );

  const dismissNotification = React.useCallback(
    (id: number) => {
      updateItems((current) =>
        current.filter(
          (item) => item.kind !== "notification" || item.id !== id,
        ),
      );
    },
    [updateItems],
  );

  React.useEffect(
    () => () => {
      removalTimers.current.forEach(clearTimeout);
      removalTimers.current.clear();
      itemsRef.current = [];
    },
    [],
  );

  return React.useMemo(
    () => ({
      items,
      beginJob,
      endJob,
      addNotification,
      dismissNotification,
    }),
    [items, beginJob, endJob, addNotification, dismissNotification],
  );
}

export default useAppFeedback;
