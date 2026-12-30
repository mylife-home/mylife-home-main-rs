import { FunctionComponent, useState, useCallback, useEffect } from 'react';
import { useModal } from 'react-modal-hook';
import Dialog from '@mui/material/Dialog';
import DialogTitle from '@mui/material/DialogTitle';
import DialogContent from '@mui/material/DialogContent';
import DialogActions from '@mui/material/DialogActions';
import Button from '@mui/material/Button';

import { UiControlTextData } from '../../../../../api/project-manager';
import { TransitionProps } from '../../../../dialogs/common';
import SplitPane from '../../../../lib/split-pane';
import { useTabPanelId, TabIdContext } from '../../../../lib/tab-panel';
import CodeEditor from './code-editor';
import TestPanel from './test-panel';

export type DialogResult = { status: 'ok'; updateData: UiControlTextData; } | { status: 'cancel'; updateData?: undefined; };

export function useFormatEditorDialog() {
  const tabId = useTabPanelId();
  // both set before the dialog is shown
  const [initialText, setInitialText] = useState<UiControlTextData>();
  const [onResult, setOnResult] = useState<(result: DialogResult) => void>();

  const [showModal, hideModal] = useModal(({ in: open, onExited }: TransitionProps) => {
    // bind modal to current tab
    return (
      <TabIdContext.Provider value={tabId}>
        <FormatDialog open={open} hideModal={hideModal} onExited={onExited} initialText={initialText!} onResult={onResult!} />
      </TabIdContext.Provider>
    );
  }, [initialText, onResult, tabId]);

  return useCallback((initialText: UiControlTextData) => new Promise<DialogResult>(resolve => {
    setInitialText(initialText);

    // else useState think resolve is a state updater
    setOnResult(() => resolve);

    showModal();
  }), [setInitialText, setOnResult, showModal]);
}

interface FormatDialogProps {
  open: boolean;
  hideModal: () => void;
  onExited?: () => void;
  initialText: UiControlTextData;
  onResult: (result: DialogResult) => void;
}

const FormatDialog: FunctionComponent<FormatDialogProps> = ({ open, hideModal, onExited, initialText, onResult }) => {
  const [format, setFormat] = useState(initialText.format);
  const [context, setContext] = useState(initialText.context);

  useEffect(() => {
    setFormat(initialText.format);
    setContext(initialText.context);
  }, [initialText]);

  const updateTestValue = useCallback((index: number, testValue: any) => setContext(context => {
    return context.map((item, itemIndex) => {
      if (itemIndex === index) {
        return { ...item, testValue };
      } else {
        return item;
      }
    });
  }), [setContext]);

  const cancel = () => {
    hideModal();
    onResult({ status: 'cancel' });
  };

  const validate = () => {
    hideModal();
    onResult({ status: 'ok', updateData: { format, context } });
  };

  return (
    <Dialog aria-labelledby="dialog-title" open={open} slotProps={{ transition: { onExited }, paper: { sx: { height: 'calc(100% - 64px)' /* same as fullWidth */ } } }} onClose={cancel} maxWidth="xl" fullWidth>
      <DialogTitle id="dialog-title">Format</DialogTitle>
    
      <DialogContent dividers sx={{ position: 'relative', p: 0 }}>
        <SplitPane defaultSize={300} minSize={300}>
          <TestPanel format={format} context={context} updateTestValue={updateTestValue} />
          <CodeEditor value={format} onChange={setFormat} />
        </SplitPane>
      </DialogContent>
    
      <DialogActions>
        <Button color="primary" onClick={validate}>OK</Button>
        <Button onClick={cancel}>Annuler</Button>
      </DialogActions>
    </Dialog>
  );
};
