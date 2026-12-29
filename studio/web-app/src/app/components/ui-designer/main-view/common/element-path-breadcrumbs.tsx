import React, { FunctionComponent } from 'react';
import { makeStyles } from 'tss-react/mui';
import Breadcrumbs from '@mui/material/Breadcrumbs';
import Typography, { TypographyProps } from '@mui/material/Typography';
import Tooltip from '@mui/material/Tooltip';
import NavigateNextIcon from '@mui/icons-material/NavigateNext';
import HomeIcon from '@mui/icons-material/Home';

import { UiElementPath, UiElementPathNode } from '../../../../store/ui-designer/types';
import { WindowIcon, TemplateIcon, ImageIcon, TextIcon, ActionIcon, BindingIcon } from '../../../lib/icons';

const useStyles = makeStyles()((theme) => ({
  node: {
    display: 'flex',
    alignItems: 'center',
  },
  icon: {
    marginRight: theme.spacing(1),
    width: '1em',
    height: '1em',
  },
}));

const ElementPathBreadcrumbs: FunctionComponent<{ className?: string; item: UiElementPath }> = ({ className, item }) => {
  return (
    <Breadcrumbs separator={<NavigateNextIcon fontSize="small" />} className={className}>
      {item.map((node, index) => (
        <ElementPathNode key={index} color="textPrimary" node={node} />
      ))}
    </Breadcrumbs>
  );
};

export default ElementPathBreadcrumbs;

export const ElementPathNode: FunctionComponent<TypographyProps & { node: UiElementPathNode }> = ({ node, className, ...props }) => {
  const { classes, cx } = useStyles();
  return (
    <Typography className={cx(classes.node, className)}>
      {renderIcon(node, classes.icon)}
      {node.id}
    </Typography>
  );
};

function renderIcon(node: UiElementPathNode, className: string) {
  switch (node.type) {
    case 'default-window':
      return (
        <Tooltip title="Fenêtre par défaut">
          <HomeIcon className={className} />
        </Tooltip>
      );

    case 'window':
      return (
        <Tooltip title="Fenêtre">
          <WindowIcon className={className} />
        </Tooltip>
      );

    case 'template':
      return (
        <Tooltip title="Template">
          <TemplateIcon className={className} />
        </Tooltip>
      );
  
    case 'control':
      return (
        <Tooltip title="Contrôle">
          <ImageIcon className={className} />
        </Tooltip>
      );
  
    case 'control-type':
      return (
        <Tooltip title="Type de contrôle">
          <ImageIcon className={className} />
        </Tooltip>
      );

    case 'template-instance':
      return (
        <Tooltip title="Instance de template">
          <TemplateIcon className={className} />
        </Tooltip>
      );

    case 'action':
      return (
        <Tooltip title="Action">
          <ActionIcon className={className} />
        </Tooltip>
      );

    case 'action-type':
      return (
        <Tooltip title="Type d'action">
          <ActionIcon className={className} />
        </Tooltip>
      );

    case 'context-item':
      return (
        <Tooltip title="Item de contexte de texte">
          <TextIcon className={className} />
        </Tooltip>
      );

    case 'map-item':
      return (
        <Tooltip title="Item de mapping d'image">
          <ImageIcon className={className} />
        </Tooltip>
      );

    case 'template-binding':
      return (
        <Tooltip title="Binding">
          <BindingIcon className={className} />
        </Tooltip>
      );

    default:
      throw new Error(`Unsupported node type: '${node.type}'`);
  }
}
