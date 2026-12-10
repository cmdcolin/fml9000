import { useEffect, useRef } from "react";
import { create } from "zustand";
import styles from "./InputDialog.module.css";

interface DialogOptions {
  title: string;
  placeholder?: string;
  defaultValue?: string;
}

interface DialogRequest extends DialogOptions {
  resolve: (value: string | null) => void;
}

const useDialog = create<{ request: DialogRequest | null }>(() => ({ request: null }));

export function showInputDialog(opts: DialogOptions) {
  return new Promise<string | null>((resolve) => {
    useDialog.setState({ request: { ...opts, resolve } });
  });
}

export function InputDialog() {
  const request = useDialog((s) => s.request);
  return request && <Modal request={request} />;
}

function Modal({ request }: { request: DialogRequest }) {
  const ref = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    ref.current?.showModal();
    ref.current?.querySelector("input")?.select();
  }, []);

  function close(value: string | null) {
    request.resolve(value);
    useDialog.setState({ request: null });
  }

  return (
    <dialog ref={ref} className={styles.dialog} onClose={() => close(null)}>
      <form
        className={styles.form}
        onSubmit={(e) => {
          e.preventDefault();
          const value = new FormData(e.currentTarget).get("value");
          close(typeof value === "string" && value.trim() ? value.trim() : null);
        }}
      >
        <h3 className={styles.title}>{request.title}</h3>
        <input
          name="value"
          type="text"
          className={styles.input}
          placeholder={request.placeholder}
          defaultValue={request.defaultValue}
        />
        <div className={styles.buttons}>
          <button type="button" className={styles.cancelBtn} onClick={() => close(null)}>
            Cancel
          </button>
          <button type="submit" className={styles.submitBtn}>
            OK
          </button>
        </div>
      </form>
    </dialog>
  );
}
