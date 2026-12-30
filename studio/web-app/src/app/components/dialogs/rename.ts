import { useInputDialog } from './input';

export type RenameResult = { status: 'ok'; newName: string; } | { status: 'cancel'; newName?: undefined; };

export function useRenameDialog(existingNames: string[], currentName: string, message: string) {
  const showInput = useInputDialog();

  const options = {
    title: 'Nouveau nom',
    message,
    initialText: currentName,
    validator(newName: string) {
      if (newName === currentName) {
        return; // permitted, but won't do anything
      }
      if (!newName) {
        return 'Nom vide';
      }
      if (existingNames.includes(newName)) {
        return 'Ce nom existe déjà';
      }
    }
  };

  return async (): Promise<RenameResult> => {
    const { status, text: newName } = await showInput(options);
    // an unchanged name is a cancel
    if (status === 'cancel' || currentName === newName) {
      return { status: 'cancel' };
    }

    return { status, newName };
  };
}