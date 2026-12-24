import useAppFeedbackContext from "@/context/AppFeedbackContext";
import "./AppFeedbackStream.scss";

function AppFeedbackStream() {
  const { items, dismissNotification } = useAppFeedbackContext();

  if (items.length === 0) {
    return null;
  }

  return (
    <aside className="app-feedback-stream" aria-label="Application feedback">
      {items.map((item) =>
        item.kind === "job" ? (
          <div className="app-feedback-job" key={item.id} role="status">
            <span>{item.message}</span>
            {item.completedAt === undefined ? (
              <span className="app-feedback-spinner" aria-hidden="true" />
            ) : (
              <span
                className="app-feedback-complete"
                role="img"
                aria-label="Completed"
              >
                ✓
              </span>
            )}
          </div>
        ) : (
          <div
            className={`app-feedback-notification app-feedback-notification--${item.type}`}
            key={item.id}
            role="alert"
          >
            <div>
              <strong>HTTP Status: {item.status}</strong> {item.message}
            </div>
            <button
              type="button"
              onClick={() => dismissNotification(item.id)}
              aria-label={`Dismiss ${item.type} notification`}
            >
              Dismiss
            </button>
          </div>
        ),
      )}
    </aside>
  );
}

export default AppFeedbackStream;
