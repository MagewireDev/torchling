import torchling as tl

class Tensor:
    def __init__(self,data,shape):
        self._tensor = tl.Tensor(data, shape)


    @classmethod
    def from_rust(cls, rust_tensor):
        obj = cls.__new__(cls)
        obj._tensor = rust_tensor
        return obj
    
    def __repr__(self):
        return f"Tensor(data={self._tensor.data}, shape={self._tensor.shape})"

tensor = Tensor([1,2,3,4], [2,2])

print(tensor)

