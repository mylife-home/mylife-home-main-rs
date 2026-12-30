import { ReactNode, FunctionComponent, PropsWithChildren, useMemo, useState, useEffect, useCallback } from 'react';
import { useSelector } from 'react-redux';
import Box from '@mui/material/Box';
import IconButton from '@mui/material/IconButton';
import EditIcon from '@mui/icons-material/Edit';
import CheckIcon from '@mui/icons-material/Check';
import ClearIcon from '@mui/icons-material/Clear';

import { useAppDispatch } from '../../../lib/use-app-dispatch';
import { useTabPanelId } from '../../../lib/tab-panel';
import { AppState } from '../../../../store/types';
import { getStyle } from '../../../../store/ui-designer/selectors';
import { setStyle } from '../../../../store/ui-designer/actions';
import { Detail, DetailTitle, DetailToolbar } from '../common/list-detail-layout';
import JssEditor from './jss-editor';

export type DisplayStyle = 'view' | 'edit';

const Display : FunctionComponent<{ id: string; }> = ({ id }) => {
  const [displayStyle, setDisplayStyle] = useState<DisplayStyle>('view');

  useEffect(() => {
    setDisplayStyle('view');
  }, [id]);

  switch (displayStyle) {
    case 'view':
      return (
        <DisplayViewer id={id} onToEdit={() => setDisplayStyle('edit')} />
      );

    case 'edit':
      return (
        <DisplayEditor id={id} onToView={() => setDisplayStyle('view')} />
      );
  }
};

export default Display;

const DisplayViewer: FunctionComponent<{ id: string; onToEdit: () => void }> = ({ id, onToEdit }) => {
  const style = useSelector((state: AppState) => getStyle(state, id));
  const editorValue = useMemo(() => JSON.stringify(style.properties, null, 2), [style.properties]);

  return (
    <DisplayTemplate id={id} buttons={
      <IconButton onClick={onToEdit}>
        <EditIcon />
      </IconButton>
    }>
      <JssEditor value={editorValue} />
    </DisplayTemplate>
  );
};

const DisplayEditor: FunctionComponent<{ id: string; onToView: () => void }> = ({ id, onToView }) => {
  const style = useSelector((state: AppState) => getStyle(state, id));
  const setStyle = useSetStyle(id);
  const [editorValue, setEditorValue] = useState('');

  const canValidate = useMemo(() => {
    try {
      const value = JSON.parse(editorValue);
      return typeof value === 'object' && !Array.isArray(value) && value !== null;
    } catch(err) {
      return false;
    }
  }, [editorValue]);

  useEffect(() => {
    setEditorValue(JSON.stringify(style.properties, null, 2));
  }, [style.properties]);

  const cancel = onToView;
  const validate = () => {
    setStyle(JSON.parse(editorValue));
    onToView();
  };

  return (
    <DisplayTemplate id={id} buttons={
      <>
        <IconButton onClick={validate} disabled={!canValidate}>
          <CheckIcon />
        </IconButton>
        <IconButton onClick={cancel}>
          <ClearIcon />
        </IconButton>
      </>
    }>
      <JssEditor value={editorValue} onChange={setEditorValue} />
    </DisplayTemplate>
  );
};

const DisplayTemplate: FunctionComponent<PropsWithChildren<{ id: string; buttons: ReactNode; }>> = ({ id, buttons, children }) => {
  const style = useSelector((state: AppState) => getStyle(state, id));

  return (
    <Detail>

      <DetailToolbar>
        {buttons}

        <DetailTitle variant="h6">
          {style.styleId}
        </DetailTitle>
      </DetailToolbar>

      <Box sx={{ flex: '1 1 auto', position: 'relative' }}>
        {children}
      </Box>
    </Detail>
  );
};

function useSetStyle(id: string) {
  const tabId = useTabPanelId();
  const { styleId } = useSelector((state: AppState) => getStyle(state, id));
  const dispatch = useAppDispatch();

  return useCallback((properties: object) => dispatch(setStyle({ tabId, style: { id, styleId, properties } })), [dispatch, tabId, id, styleId]);
}
