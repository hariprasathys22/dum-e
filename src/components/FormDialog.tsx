import { useState, type ReactNode } from "react";
import { Modal } from "./Modal";

interface FormDialogProps {
  title: string;
  submitLabel: string;
  onSubmit: () => Promise<void>;
  onClose: () => void;
  children?: ReactNode;
  wide?: boolean;
  danger?: boolean;
}

/** A modal form that stays open, keeps the input and shows the reason when saving fails. */
export function FormDialog(props: FormDialogProps) {
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  return (
    <Modal title={props.title} onClose={props.onClose} wide={props.wide}>
      <form
        className="form"
        onSubmit={async (e) => {
          e.preventDefault();
          if (saving) return;
          setSaving(true);
          setError(null);
          try {
            await props.onSubmit();
          } catch (reason) {
            setError(reason instanceof Error ? reason.message : String(reason));
            setSaving(false);
          }
        }}
      >
        <div className="form-body">
          {props.children}
          {error && (
            <p className="form-error" role="alert">
              Not saved. {error}
            </p>
          )}
        </div>
        <footer className="modal-footer">
          <button type="button" className="button" onClick={props.onClose}>
            Cancel
          </button>
          <button
            type="submit"
            className={props.danger ? "button button-danger" : "button button-primary"}
            disabled={saving}
          >
            {props.submitLabel}
          </button>
        </footer>
      </form>
    </Modal>
  );
}
