import { useEffect, useState } from "react";

/**
 * LocalStorage-backed React state hook preserving workbench glossaries and brands across reloads.
 */
export function usePersistentState<T>(key: string, initialValue: T): [T, (val: T) => void] {
  const [value, setValue] = useState<T>(() => {
    try {
      const saved = window.localStorage.getItem(key);
      return saved ? (JSON.parse(saved) as T) : initialValue;
    } catch {
      return initialValue;
    }
  });

  useEffect(() => {
    try {
      window.localStorage.setItem(key, JSON.stringify(value));
    } catch {
      // Ignore storage quota errors in private browsing modes
    }
  }, [key, value]);

  return [value, setValue];
}
