import { FunctionComponent } from 'react';
import { styled, SxProps, Theme } from '@mui/material/styles';
import Breadcrumbs from '@mui/material/Breadcrumbs';
import Typography from '@mui/material/Typography';
import Tooltip from '@mui/material/Tooltip';
import NavigateNextIcon from '@mui/icons-material/NavigateNext';
import HomeIcon from '@mui/icons-material/Home';

import { UiElementPath, UiElementPathNode } from '../../../../store/ui-designer/types';
import { WindowIcon, TemplateIcon, ImageIcon, TextIcon, ActionIcon, BindingIcon } from '../../../lib/icons';

const Node = styled(Typography)(({ theme }) => ({
  display: 'flex',
  alignItems: 'center',

  '& > svg': {
    marginRight: theme.spacing(1),
  },
}));

const ElementPathBreadcrumbs: FunctionComponent<{ sx?: SxProps<Theme>; item: UiElementPath }> = ({ sx, item }) => {
  return (
    <Breadcrumbs separator={<NavigateNextIcon fontSize="small" />} sx={sx}>
      {item.map((node, index) => (
        <ElementPathNode key={index} node={node} />
      ))}
    </Breadcrumbs>
  );
};

export default ElementPathBreadcrumbs;

export const ElementPathNode: FunctionComponent<{ node: UiElementPathNode }> = ({ node }) => {
  return (
    <Node>
      {renderIcon(node)}
      {node.id}
    </Node>
  );
};

function renderIcon(node: UiElementPathNode) {
  switch (node.type) {
    case 'default-window':
      return (
        <Tooltip title="Fenêtre par défaut">
          <HomeIcon />
        </Tooltip>
      );

    case 'window':
      return (
        <Tooltip title="Fenêtre">
          <WindowIcon />
        </Tooltip>
      );

    case 'template':
      return (
        <Tooltip title="Template">
          <TemplateIcon />
        </Tooltip>
      );
  
    case 'control':
      return (
        <Tooltip title="Contrôle">
          <ImageIcon />
        </Tooltip>
      );
  
    case 'control-type':
      return (
        <Tooltip title="Type de contrôle">
          <ImageIcon />
        </Tooltip>
      );

    case 'template-instance':
      return (
        <Tooltip title="Instance de template">
          <TemplateIcon />
        </Tooltip>
      );

    case 'action':
      return (
        <Tooltip title="Action">
          <ActionIcon />
        </Tooltip>
      );

    case 'action-type':
      return (
        <Tooltip title="Type d'action">
          <ActionIcon />
        </Tooltip>
      );

    case 'context-item':
      return (
        <Tooltip title="Item de contexte de texte">
          <TextIcon />
        </Tooltip>
      );

    case 'map-item':
      return (
        <Tooltip title="Item de mapping d'image">
          <ImageIcon />
        </Tooltip>
      );

    case 'template-binding':
      return (
        <Tooltip title="Binding">
          <BindingIcon />
        </Tooltip>
      );

    default:
      throw new Error(`Unsupported node type: '${node.type}'`);
  }
}
