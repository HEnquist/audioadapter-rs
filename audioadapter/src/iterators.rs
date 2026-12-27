use core::marker::PhantomData;

use crate::Adapter;

// -------------------- Iterators returning immutable samples --------------------

/// A trait providing convenient iteration through frames and/or channels
/// of an [Adapter].
pub trait AdapterIterators<T>: Adapter<T> {
    /// Get an iterator that yields the sample value of the specified channel.
    fn iter_channel(&self, channel: usize) -> Option<ChannelSamples<'_, Self, T>>;

    /// Get an iterator that yields iterators for the channels.
    fn iter_channels(&self) -> Channels<'_, Self, T>;

    /// Get an iterator that yields the sample values of the specified frame.
    fn iter_frame(&self, frame: usize) -> Option<FrameSamples<'_, Self, T>>;

    /// Get an iterator that yields iterators for the frames.
    fn iter_frames(&self) -> Frames<'_, Self, T>;
}

impl<T, U> AdapterIterators<T> for U
where
    U: Adapter<T>,
{
    fn iter_channel(&self, channel: usize) -> Option<ChannelSamples<'_, U, T>> {
        ChannelSamples::new(self, channel)
    }

    fn iter_channels(&self) -> Channels<'_, U, T> {
        Channels::new(self)
    }

    fn iter_frame(&self, frame: usize) -> Option<FrameSamples<'_, U, T>> {
        FrameSamples::new(self, frame)
    }

    fn iter_frames(&self) -> Frames<'_, U, T> {
        Frames::new(self)
    }
}

/// An iterator that yields the sample values of a channel.
pub struct ChannelSamples<'b, A: Adapter<T> + ?Sized, T> {
    phantom: PhantomData<T>,
    buf: &'b A,
    frame: usize,
    nbr_frames: usize,
    channel: usize,
}

impl<'b, A: Adapter<T> + ?Sized, T> ChannelSamples<'b, A, T> {
    pub fn new(buffer: &'b A, channel: usize) -> Option<ChannelSamples<'b, A, T>> {
        if channel >= buffer.channels() {
            return None;
        }
        let nbr_frames = buffer.frames();
        Some(ChannelSamples {
            phantom: PhantomData,
            buf: buffer,
            frame: 0,
            nbr_frames,
            channel,
        })
    }
}

impl<A: Adapter<T> + ?Sized, T> Iterator for ChannelSamples<'_, A, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.frame >= self.nbr_frames {
            return None;
        }
        let val = unsafe { self.buf.read_sample_unchecked(self.channel, self.frame) };
        self.frame += 1;
        Some(val)
    }
}

/// An iterator that yields the samples values of a frame.
pub struct FrameSamples<'b, A: Adapter<T> + ?Sized, T> {
    phantom: PhantomData<T>,
    buf: &'b A,
    frame: usize,
    nbr_channels: usize,
    channel: usize,
}

impl<'b, A: Adapter<T> + ?Sized, T> FrameSamples<'b, A, T> {
    pub fn new(buffer: &'b A, frame: usize) -> Option<FrameSamples<'b, A, T>> {
        if frame >= buffer.frames() {
            return None;
        }
        let nbr_channels = buffer.channels();
        Some(FrameSamples {
            phantom: PhantomData,
            buf: buffer,
            channel: 0,
            nbr_channels,
            frame,
        })
    }
}

impl<A: Adapter<T> + ?Sized, T> Iterator for FrameSamples<'_, A, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.channel >= self.nbr_channels {
            return None;
        }
        let val = unsafe { self.buf.read_sample_unchecked(self.channel, self.frame) };
        self.channel += 1;
        Some(val)
    }
}

// -------------------- Iterators returning immutable iterators --------------------

/// An iterator that yields a [ChannelSamples] iterator for each channel of an [Adapter].
pub struct Channels<'b, A: Adapter<T> + ?Sized, T> {
    phantom: PhantomData<T>,
    buf: &'b A,
    nbr_channels: usize,
    channel: usize,
}

impl<'b, A: Adapter<T> + ?Sized, T> Channels<'b, A, T> {
    pub fn new(buffer: &'b A) -> Channels<'b, A, T> {
        let nbr_channels = buffer.channels();
        Channels {
            phantom: PhantomData,
            buf: buffer,
            channel: 0,
            nbr_channels,
        }
    }
}

impl<'b, A: Adapter<T> + ?Sized, T> Iterator for Channels<'b, A, T> {
    type Item = ChannelSamples<'b, A, T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.channel >= self.nbr_channels {
            return None;
        }
        let val = ChannelSamples::new(self.buf, self.channel).unwrap();
        self.channel += 1;
        Some(val)
    }
}

/// An iterator that yields a [FrameSamples] iterator for each frame of an [Adapter].
pub struct Frames<'b, A: Adapter<T> + ?Sized, T> {
    phantom: PhantomData<T>,
    buf: &'b A,
    nbr_frames: usize,
    frame: usize,
}

impl<'b, A: Adapter<T> + ?Sized, T> Frames<'b, A, T> {
    pub fn new(buffer: &'b A) -> Frames<'b, A, T> {
        let nbr_frames = buffer.frames();
        Frames {
            phantom: PhantomData,
            buf: buffer,
            frame: 0,
            nbr_frames,
        }
    }
}

impl<'b, A: Adapter<T> + ?Sized, T> Iterator for Frames<'b, A, T>
where
    T: Clone,
{
    type Item = FrameSamples<'b, A, T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.frame >= self.nbr_frames {
            return None;
        }
        let val = FrameSamples::new(self.buf, self.frame).unwrap();
        self.frame += 1;
        Some(val)
    }
}

//   _____         _
//  |_   _|__  ___| |_ ___
//    | |/ _ \/ __| __/ __|
//    | |  __/\__ \ |_\__ \
//    |_|\___||___/\__|___/

#[cfg(test)]
mod tests {
    extern crate alloc;
    use crate::tests::MinimalAdapter;
    use alloc::vec;

    use super::*;

    #[test]
    fn interleaved() {
        let data = vec![1_i32, 4, 2, 5, 3, 6];
        let buffer = MinimalAdapter::new_from_vec(data, 2, 3);
        let mut val: i32 = 1;
        for channel in buffer.iter_channels() {
            for sample in channel {
                assert_eq!(sample, val);
                val += 1;
            }
        }
    }

    #[test]
    fn sequential() {
        let data = vec![1_i32, 2, 3, 4, 5, 6];
        let buffer = MinimalAdapter::new_from_vec(data, 2, 3);
        let mut val: i32 = 1;
        for frame in buffer.iter_frames() {
            for sample in frame {
                assert_eq!(sample, val);
                val += 1;
            }
        }
    }
}
