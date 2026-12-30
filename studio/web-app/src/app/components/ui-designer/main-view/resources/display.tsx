import { ChangeEvent, FunctionComponent, useState } from 'react';
import { useSelector } from 'react-redux';
import Radio from '@mui/material/Radio';
import RadioGroup from '@mui/material/RadioGroup';
import FormControlLabel from '@mui/material/FormControlLabel';
import Typography from '@mui/material/Typography';

import { AppState } from '../../../../store/types';
import { getResource } from '../../../../store/ui-designer/selectors';
import { Detail, DetailTitle, DetailToolbar } from '../common/list-detail-layout';
import Image, { useImageSizeWithElement } from './image';
import { makeDataUrl } from './utils';

export type DisplayStyle = 'fit' | 'original';

const Display : FunctionComponent<{ id: string; }> = ({ id }) => {
  const resource = useSelector((state: AppState) => getResource(state, id));
  const url = makeDataUrl(resource);
  const [size, onLoad] = useImageSizeWithElement(url);
  const [style, setStyle] = useState<DisplayStyle>('fit');

  const handleChangeStyle = (event: ChangeEvent<HTMLInputElement>) => {
    setStyle(event.currentTarget.value as DisplayStyle);
  };

  return (
    <Detail>

      <DetailToolbar>
        <RadioGroup row value={style} onChange={handleChangeStyle}>
          <FormControlLabel value="fit" control={<Radio color="primary" />} label="Fit" />
          <FormControlLabel value="original" control={<Radio color="primary" />} label="Original" />
        </RadioGroup>

        <DetailTitle variant="h6">
          {resource.resourceId}
        </DetailTitle>

        {size && (
          <Typography>{`${size.width} x ${size.height}`}</Typography>
        )}
      </DetailToolbar>

      <Image source={url} onLoad={onLoad} style={style} />

    </Detail>
  );
};

export default Display;
