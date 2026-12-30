import { FunctionComponent, useState, useMemo, useEffect } from 'react';
import { useSelector } from 'react-redux';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import ListItem from '@mui/material/ListItem';
import ListItemButton from '@mui/material/ListItemButton';
import ListItemText from '@mui/material/ListItemText';
import ListItemIcon from '@mui/material/ListItemIcon';
import Divider from '@mui/material/Divider';
import EditIcon from '@mui/icons-material/Edit';
import DeleteIcon from '@mui/icons-material/Delete';
import AddIcon from '@mui/icons-material/Add';

import { useAppDispatch } from '../../../lib/use-app-dispatch';
import DeleteButton from '../../../lib/delete-button';
import { Container, Title } from '../../../lib/main-view-layout';
import { StyleIcon } from '../../../lib/icons';
import { useTabSelector } from '../../../lib/use-tab-selector';
import { useRenameDialog } from '../../../dialogs/rename';
import { useInputDialog } from '../../../dialogs/input';
import { useFireAsync } from '../../../lib/use-error-handling';
import { useTabPanelId } from '../../../lib/tab-panel';
import { AppState } from '../../../../store/types';
import { getStylesIds, getStyle, getStylesMap, makeGetStyleUsage } from '../../../../store/ui-designer/selectors';
import { setStyle, clearStyle, renameStyle } from '../../../../store/ui-designer/actions';
import { UiStyle } from '../../../../store/ui-designer/types';
import { useRemoveUsageConfirmDialog } from '../common/remove-usage-confirm-dialog';
import { ItemList, Root } from '../common/list-detail-layout';
import Display from './display';

const Styles: FunctionComponent = () => {
  const fireAsync = useFireAsync();
  const { setStyle } = useStylesActions();
  const stylesIds = useTabSelector(getStylesIds);
  const [selection, select] = useSelection();
  const showNewNameDialog = useNewNameDialog();

  const onNew = () =>
    fireAsync(async () => {
      const { status, id } = await showNewNameDialog();
      if (status === 'ok') {
        setStyle({ id: null, styleId: id, properties: {} });
      }
    });

  return (
    <Container
      title={
        <>
          <Title text="Styles" icon={StyleIcon} />

          <Tooltip title="Nouveau style">
            <IconButton sx={{ color: 'success.main' }} onClick={onNew}>
              <AddIcon />
            </IconButton>
          </Tooltip>
        </>
      }
    >
      <Root>
        <ItemList disablePadding>
          {stylesIds.map((id) => (
            <StyleItem key={id} id={id} selected={selection === id} onSelect={() => select(id)} />
          ))}
        </ItemList>

        <Divider orientation="vertical" />
        
        {selection && (
          <Display id={selection} />
        )}
      </Root>
    </Container>
  );
};

export default Styles;

const StyleItem: FunctionComponent<{ id: string; selected: boolean; onSelect: () => void; }> = ({ id, selected, onSelect }) => {
  const getStyleUsage = useMemo(() => makeGetStyleUsage(), []);
  const styles = useTabSelector(getStylesIds);
  const style = useSelector((state: AppState) => getStyle(state, id));
  const usage = useTabSelector((state, tabId) => getStyleUsage(state, tabId, id));
  const { renameStyle, clearStyle } = useStylesActions();
  const fireAsync = useFireAsync();
  const showRenameDialog = useRenameDialog(styles, style.styleId, 'Entrer le nouveau nom de style');
  const showRemoveUsageConfirmDialog = useRemoveUsageConfirmDialog();

  const onRename = () =>
    fireAsync(async () => {
      const { status, newName } = await showRenameDialog();
      if (status === 'ok') {
        renameStyle(style.id, newName);
      }
    });
    
  const onRemoveWithUsage = () =>
    fireAsync(async () => {
      const { status } = await showRemoveUsageConfirmDialog({ 
        title: 'Supprimer le style',
        message: 'Le style est utilisé :',
        usage
      });
      
      if (status === 'ok') {
        clearStyle(style.id);
      }
    });

  const onRemove = () => {
    clearStyle(style.id);
  };

  return (
    <ListItem
      disablePadding
      secondaryAction={
        <>
          <Tooltip title="Renommer">
            <IconButton onClick={onRename}>
              <EditIcon />
            </IconButton>
          </Tooltip>

          {usage.length === 0 ? (
            <DeleteButton icon tooltip="Supprimer" onConfirmed={onRemove} />
          ) : (
            <Tooltip title="Supprimer">
              <IconButton sx={{ color: 'error.main' }} onClick={onRemoveWithUsage}>
                <DeleteIcon />
              </IconButton>
            </Tooltip>
          )}
        </>
      }
    >
      <ListItemButton selected={selected} onClick={onSelect}>
        <ListItemIcon>
          <StyleIcon />
        </ListItemIcon>

        <ListItemText primary={style.styleId} />
      </ListItemButton>
    </ListItem>
  );
};

function useStylesActions() {
  const tabId = useTabPanelId();
  const dispatch = useAppDispatch();

  return useMemo(() => ({
    setStyle: (style: UiStyle) => dispatch(setStyle({ tabId, style })),
    clearStyle: (styleId: string) => dispatch(clearStyle({ styleId })),
    renameStyle: (styleId: string, newId: string) => dispatch(renameStyle({ styleId, newId })),
  }), [dispatch, tabId]);
}

function useNewNameDialog() {
  const showDialog = useInputDialog();
  const stylesIds = useTabSelector(getStylesIds);
  const stylesMap = useSelector(getStylesMap);
  const stylesNames = useMemo(() => stylesIds.map(id => stylesMap[id].styleId), [stylesIds, stylesMap]);

  return async (initialId: string = null) => {
    const options = {
      title: 'Nouveau nom',
      message: 'Entrer un nom de style',
      initialText: initialId || 'Nouveau style',
      validator(newId: string) {
        if (!newId) {
          return 'Nom vide';
        }
        if (newId === initialId) {
          return;
        }
        if (stylesNames.includes(newId)) {
          return 'Ce nom existe déjà';
        }
      },
    };

    const { status, text: id } = await showDialog(options);
    return { status, id };
  };
}

function useSelection(): [string, (id: string) => void] {
  const ids = useTabSelector(getStylesIds);
  const [selection, select] = useState<string>(null);
  const idSet = useMemo(() => new Set(ids), [ids]);

  // auto-reset selection to null if id does not exist anymore (deleted/renamed)
  useEffect(() => {
    if (selection && !idSet.has(selection)) {
      select(null);
    }
  }, [selection, idSet]);

  const finalSelection = idSet.has(selection) ? selection : null;

  return [finalSelection, select];
}
