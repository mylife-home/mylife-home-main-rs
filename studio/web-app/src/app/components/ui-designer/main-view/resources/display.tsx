import React, { ChangeEvent, FunctionComponent, useState } from 'react';
import { useSelector } from 'react-redux';
import { darken } from '@mui/material/styles';
import { makeStyles } from 'tss-react/mui';
import Toolbar from '@mui/material/Toolbar';
import Radio from '@mui/material/Radio';
import RadioGroup from '@mui/material/RadioGroup';
import FormControlLabel from '@mui/material/FormControlLabel';
import Typography from '@mui/material/Typography';

import { AppState } from '../../../../store/types';
import { getResource } from '../../../../store/ui-designer/selectors';
import Image, { useImageSizeWithElement } from './image';
import { makeDataUrl } from './utils';

const useStyles = makeStyles()((theme) => ({
  container: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'stretch',
  },
  image: {
    flex: '1 1 auto',
  },
  toolbar: {
    backgroundColor: darken(theme.palette.background.paper, 0.03)
  },
  toolbarTitle: {
    flex: 1,
    textAlign: 'center',
  }
}));

export type DisplayStyle = 'fit' | 'original';

const Display : FunctionComponent<{ id: string; className?: string; }> = ({ id, className }) => {
  const { classes, cx } = useStyles();
  const resource = useSelector((state: AppState) => getResource(state, id));
  const url = makeDataUrl(resource);
  const [size, onLoad] = useImageSizeWithElement(url);
  const [style, setStyle] = useState<DisplayStyle>('fit');

  const handleChangeStyle = (event: ChangeEvent<HTMLInputElement>) => {
    setStyle(event.currentTarget.value as DisplayStyle);
  };

  return (
    <div className={cx(classes.container, className)}>

      <Toolbar className={classes.toolbar}>
        <RadioGroup row value={style} onChange={handleChangeStyle}>
          <FormControlLabel value="fit" control={<Radio color="primary" />} label="Fit" />
          <FormControlLabel value="original" control={<Radio color="primary" />} label="Original" />
        </RadioGroup>

        <Typography variant="h6" className={classes.toolbarTitle}>
          {resource.resourceId}
        </Typography>

        {size && (
          <Typography className={classes.toolbar}>{`${size.width} x ${size.height}`}</Typography>
        )}
      </Toolbar>

      <Image className={classes.image} source={url} onLoad={onLoad} style={style} />

    </div>
  );
};

export default Display;